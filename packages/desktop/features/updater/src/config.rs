//! OpenCode-specific `rune_update` configuration: dual-protocol `AnomalyFeed`
//! (`anoma.ly/release` and `opencode.ai/update`), trust policies, and host hooks.

use std::sync::Arc;
use std::time::Duration;

use rune_update::config::{
    DEFAULT_CHECK_INTERVAL, DEFAULT_INITIAL_DELAY, DEFAULT_MANIFEST_TIMEOUT,
    UpdaterConfig as RuneUpdaterConfig,
};
const DEFAULT_SERVICE_URL: &str = "https://github.com/404chat/404/releases/latest/download";
use rune_update::feed::{Feed, StaticJsonFeed, allowed_update_url, is_loopback_http};
use rune_update::hooks::{ExternalOpen, ProfileLease, UpdateHooks};
use rune_update::model::BuildChannel;
use rune_update::trust::{MacTeamPolicy, SignatureMode, TrustPolicy, WindowsPublisherPolicy};

#[cfg(target_os = "linux")]
use crate::config_os::{linux_package_name, linux_wm_class};

/// Channel bundle IDs eligible for macOS team updates (`packages/desktop/src/main/identity.ts`).
pub const TEAM_BUNDLE_ID: &str = match option_env!("OPENCODE_RUNE_BUILD_CHANNEL") {
    Some(ch) if matches!(ch.as_bytes(), b"stable") => "chat.404.desktop",
    Some(ch) if matches!(ch.as_bytes(), b"beta") => "chat.404.rune.beta",
    _ => "chat.404.desktop.dev",
};

const MAC_SIGNING_TEAM: &str = "5NZ4Q7NXJ4";

/// Clave pública Ed25519 (32 bytes) que firma los manifiestos de actualización.
/// Generada el 2026-12-27 con `rune-update-sign keygen`; la semilla privada
/// nunca viaja con el código (ver `secretos/README.md` en el repo).
const UPDATE_SIGNING_PUBLIC_KEY: [u8; 32] = [
    0xe8, 0xee, 0xca, 0x7b, 0xf2, 0x85, 0xf1, 0xbf, 0x5f, 0x3d, 0xcb, 0xe1, 0x24, 0x68, 0x07, 0x86,
    0xe9, 0x5b, 0x90, 0x5f, 0xe2, 0x37, 0x0b, 0x71, 0xba, 0x2a, 0xf9, 0x5f, 0x5e, 0x3b, 0x17, 0xe4,
];
pub(crate) const LEGACY_ENV_PREFIX: &str = "OPENCODE_UPDATE";
const HELPER_PREFIX: &str = "opencode-update-helper-";

pub(crate) const GUI_EXE_NAMES: &[&str] = &[
    "OpenCode",
    "OpenCode Dev",
    "opencode-desktop",
    "opencode-dev",
    "opencode-dev-local",
    "opencode-rune",
];

pub(crate) const EXCLUDED_SIBLING_BINARIES: &[&str] = &[
    "opencode-cli",
    "opencode-pty",
    "opencode-browser-engine",
    "opencode-office-engine",
];

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) const PREWARM_DATA_FILES: &[&str] = &[
    "opencode.sqlite",
    "opencode.sqlite-wal",
    "opencode.sqlite-shm",
    "opencode.sqlite-boot",
    "opencode.sqlite-handoff",
];

/// A trimmed non-empty environment variable value.
#[allow(clippy::disallowed_methods)]
pub(crate) fn env(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty())
}

pub(crate) fn debug_feed() -> Option<String> {
    if !cfg!(debug_assertions) {
        return None;
    }
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    {
        env("OPENCODE_RUNE_UPDATE_FEED").or_else(|| env("OPENCODE_RUNE_RELEASE_URL"))
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        env("OPENCODE_RUNE_UPDATE_FEED")
    }
}

#[cfg(target_os = "macos")]
pub(crate) fn debug_skip_gatekeeper() -> bool {
    cfg!(debug_assertions) && env("OPENCODE_RUNE_SKIP_GATEKEEPER").as_deref() == Some("1")
}

pub(crate) fn harness_opt_in() -> bool {
    let update_feed = env("OPENCODE_RUNE_UPDATE_FEED");
    let release_url = env("OPENCODE_RUNE_RELEASE_URL");
    let allow = env("OPENCODE_RUNE_ALLOW_HARNESS_UPDATES");
    rune_update::policy::opt_in_active(
        cfg!(debug_assertions),
        cfg!(any(target_os = "macos", target_os = "linux")),
        update_feed.as_deref(),
        release_url.as_deref(),
        allow.as_deref(),
    )
}

#[cfg(target_os = "macos")]
const NIX_MACOS_BUNDLE_ID_TAG: &[u8] = b"<string>chat.404.desktop.nix</string>";
#[cfg(target_os = "macos")]
const INFO_PLIST_MAX_BYTES: u64 = 16 * 1024;

/// True when `OPENCODE_DISABLE_AUTOUPDATE` is set to `1` or `true` (case-insensitive),
/// matching `packages/cli/src/services/updater.ts`.
pub(crate) fn env_autoupdate_disabled() -> bool {
    env("OPENCODE_DISABLE_AUTOUPDATE").is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"))
}

#[cfg(unix)]
fn path_in_nix_store(path: &std::path::Path) -> bool {
    path.to_string_lossy().contains("/nix/store/")
}

#[cfg(target_os = "macos")]
fn has_nix_macos_bundle_id(exe: &std::path::Path) -> bool {
    use std::io::Read as _;

    let Some(plist) = exe
        .parent()
        .and_then(std::path::Path::parent)
        .map(|contents| contents.join("Info.plist"))
    else {
        return false;
    };
    let Ok(file) = std::fs::File::open(plist) else {
        return false;
    };
    let mut buf = Vec::new();
    if file.take(INFO_PLIST_MAX_BYTES).read_to_end(&mut buf).is_err() {
        return false;
    }
    buf.windows(NIX_MACOS_BUNDLE_ID_TAG.len())
        .any(|window| window == NIX_MACOS_BUNDLE_ID_TAG)
}

/// True when the running executable belongs to a Nix install: under `/nix/store/` directly or
/// after resolving symlinks, or on macOS inside a copied `.app` bundle with the Nix bundle ID.
pub(crate) fn is_nix_install() -> bool {
    #[cfg(unix)]
    {
        let Ok(exe) = std::env::current_exe() else {
            return false;
        };
        if path_in_nix_store(&exe) {
            return true;
        }
        let canonical = std::fs::canonicalize(&exe).ok();
        if canonical.as_deref().is_some_and(path_in_nix_store) {
            return true;
        }
        #[cfg(target_os = "macos")]
        if has_nix_macos_bundle_id(&exe)
            || canonical
                .as_deref()
                .is_some_and(|path| path != exe.as_path() && has_nix_macos_bundle_id(path))
        {
            return true;
        }
        false
    }
    #[cfg(not(unix))]
    {
        false
    }
}

pub(crate) fn active_service_url() -> String {
    debug_feed().unwrap_or_else(|| DEFAULT_SERVICE_URL.to_owned())
}

fn is_unified_service(service_base: &str) -> bool {
    let Some((_, rest)) = service_base.split_once("://") else {
        return false;
    };
    let without_qf = rest.split(['?', '#']).next().unwrap_or_default();
    let (authority, path) = match without_qf.find('/') {
        Some(idx) => (&without_qf[..idx], &without_qf[idx..]),
        None => (without_qf, ""),
    };
    let host = authority
        .strip_prefix('[')
        .and_then(|s| s.split_once(']').map(|(h, _)| h))
        .unwrap_or_else(|| authority.split(':').next().unwrap_or_default());
    let is_opencode_host = host.eq_ignore_ascii_case("opencode.ai")
        || (host.len() > ".opencode.ai".len()
            && host.as_bytes()[host.len() - ".opencode.ai".len()..]
                .eq_ignore_ascii_case(b".opencode.ai"));
    let trimmed_path = path.trim_end_matches('/');
    is_opencode_host || trimmed_path.ends_with("/update") || trimmed_path.ends_with("/api")
}

fn effective_build_channel() -> &'static str {
    let ch = crate::build_channel();
    if ch == "local" {
        option_env!("OPENCODE_RUNE_BUILD_CHANNEL")
            .filter(|s| !s.is_empty())
            .unwrap_or(ch)
    } else {
        ch
    }
}

pub(crate) fn feed_channel_for(service_base: &str, build_channel: &str) -> String {
    match (is_unified_service(service_base), build_channel) {
        (_, "stable") => "stable".to_owned(),
        (true, "beta") => "beta".to_owned(),
        _ => "dev".to_owned(),
    }
}

fn wire_channel_for<'a>(service_base: &str, feed_channel: &'a str) -> &'a str {
    if is_unified_service(service_base) && feed_channel == "stable" {
        "latest"
    } else {
        feed_channel
    }
}

fn initial_delay() -> Duration {
    env("OPENCODE_RUNE_UPDATE_INITIAL_DELAY_MS")
        .and_then(|v| v.parse::<u64>().ok())
        .map_or(DEFAULT_INITIAL_DELAY, Duration::from_millis)
}

fn manifest_timeout() -> Duration {
    #[cfg(debug_assertions)]
    if crate::build_channel() == "local"
        && let Some(ms) =
            env("OPENCODE_RUNE_MANIFEST_TIMEOUT_MS").and_then(|s| s.parse::<u64>().ok())
    {
        return Duration::from_millis(ms.max(50));
    }
    DEFAULT_MANIFEST_TIMEOUT
}

fn bundle_id_for_os() -> String {
    #[cfg(target_os = "macos")]
    {
        TEAM_BUNDLE_ID.to_owned()
    }
    #[cfg(target_os = "linux")]
    {
        linux_wm_class().to_owned()
    }
    #[cfg(windows)]
    {
        crate::windows_product()
            .map(|p| p.id().to_owned())
            .unwrap_or_else(|| TEAM_BUNDLE_ID.to_owned())
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    {
        TEAM_BUNDLE_ID.to_owned()
    }
}

/// Builds OpenCode's `rune_update::config::UpdaterConfig`.
pub(crate) fn build_updater_config() -> RuneUpdaterConfig {
    let service = active_service_url();
    let build_ch = BuildChannel::parse(crate::build_channel());
    let feed_ch = feed_channel_for(&service, effective_build_channel());
    let version = crate::build_version();
    let user_agent = format!(
        "opencode/{}/{version}/desktop",
        wire_channel_for(&service, &feed_ch)
    );
    let loopback_debug = cfg!(debug_assertions) && is_loopback_http(&service);

    let mut cfg = RuneUpdaterConfig::new(crate::build_info().product_name, version)
        .with_channels(build_ch, feed_ch)
        .with_legacy_env_prefix(LEGACY_ENV_PREFIX)
        .with_helper_prefix(HELPER_PREFIX)
        .with_user_agent(user_agent)
        .with_manifest_timeout(manifest_timeout());

    cfg.app_slug = "opencode-rune".to_owned();
    cfg.bundle_id = bundle_id_for_os();
    cfg.initial_delay = initial_delay();
    cfg.check_interval = DEFAULT_CHECK_INTERVAL;
    cfg.auto_check = crate::auto_check_enabled();
    cfg.auto_install_on_ready = env("OPENCODE_RUNE_AUTO_INSTALL_ON_READY").as_deref() == Some("1");
    cfg.install_on_quit = crate::install_on_quit_enabled();
    cfg.updates_dir = crate::updates_dir();
    cfg.gui_exe_names = GUI_EXE_NAMES.iter().map(|s| (*s).to_owned()).collect();
    cfg.excluded_sibling_binaries = EXCLUDED_SIBLING_BINARIES
        .iter()
        .map(|s| (*s).to_owned())
        .collect();

    #[cfg(windows)]
    {
        cfg = cfg.with_companion_dll(win_install::DLL);
    }
    #[cfg(target_os = "macos")]
    {
        cfg.extra_warm_binaries = vec!["Contents/Resources/opencode-cli".to_owned()];
    }
    #[cfg(target_os = "linux")]
    {
        cfg.extra_warm_binaries = vec![format!("share/{}/opencode-cli", linux_package_name())];
    }

    let mac_team = {
        #[cfg(target_os = "macos")]
        {
            if loopback_debug && debug_skip_gatekeeper() {
                MacTeamPolicy::Disabled
            } else {
                MacTeamPolicy::Disabled
            }
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = loopback_debug;
            MacTeamPolicy::Disabled
        }
    };

    let windows_publisher = {
        #[cfg(windows)]
        {
            // 404: no firmamos el instalador; la integridad es el sha256 del manifiesto servido por 404.chat (HTTPS).
            let _ = loopback_debug;
            WindowsPublisherPolicy::Disabled
        }
        #[cfg(not(windows))]
        {
            WindowsPublisherPolicy::Disabled
        }
    };

    // 404: fase 1 del cierre de la cadena de actualización. Ya firmamos todos los
    // manifiestos (ver 404/make-update-manifest.mjs), pero los clientes instalados
    // antes de esta versión no tienen la clave pública: con `WhenPresent` siguen
    // actualizando sin romperse, y en cuanto reciben este build ya exigen la firma
    // en el siguiente manifiesto que lean. Pasado un tiempo prudencial (la mayoría
    // actualizada), se cambia a `SignatureMode::Required` para cerrar del todo.
    //
    // enforce_monotonic_sequence sí se activa ya: el campo `sequence` siempre ha
    // sido creciente (segundos unix) y no depende de que haya clave, así que no
    // hay nada que romper y cierra el hueco de "volver" a una versión vieja.
    cfg.trust = TrustPolicy {
        ed25519_public_keys: vec![UPDATE_SIGNING_PUBLIC_KEY],
        signature_mode: SignatureMode::WhenPresent,
        enforce_monotonic_sequence: true,
        mac_team,
        windows_publisher,
    };
    cfg
}

pub(crate) const UPDATE_ARTIFACT: &str = "desktop";

pub(crate) fn build_feed(service: &str, app_slug: &str, feed_channel: &str) -> Arc<dyn Feed> {
    // 404: el manifiesto (`schema: 1`) lo sirve 404.chat en `<servicio>/<canal>.json`, p. ej. /update/stable.json.
    let manifest = format!("{}/{feed_channel}.json", service.trim_end_matches('/'));
    // Exige que el manifiesto diga ser exactamente este app/artefacto/canal: sin esto,
    // una firma válida pero de otro manifiesto (otro canal, u otra app si la clave se
    // reutilizase alguna vez) se aceptaría igual.
    Arc::new(
        StaticJsonFeed::new(manifest)
            .with_id("404")
            .with_expected_identity(app_slug, UPDATE_ARTIFACT, feed_channel),
    )
}
/// Parses a raw `rune-update` apply-failure string (`"Could not install <ver>: <why>"` on
/// macOS/Linux or `"Failed to install update <ver>: <why>"` on Windows) and formats it once
/// through OpenCode's localized `rune.updater.applyFailed` template.
pub(crate) fn format_raw_apply_error(err: &str) -> Option<String> {
    let rest = err
        .strip_prefix("Could not install ")
        .or_else(|| err.strip_prefix("Failed to install update "))?;
    let (version, why) = rest.split_once(": ")?;
    Some(
        opencode_i18n::t!(
            "rune.updater.applyFailed",
            version = version,
            why = crate::default_plain_error(why)
        )
        .to_string(),
    )
}

/// Formats an apply-failure or updater error string once, preserving already-localized text.
pub(crate) fn format_apply_error(err: &str) -> String {
    format_raw_apply_error(err).unwrap_or_else(|| crate::plain_error(err))
}

/// Host hooks wiring profile lease, URL policy, `harness_log`, and user-facing error formatting.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct OpenCodeUpdateHooks;

impl UpdateHooks for OpenCodeUpdateHooks {
    fn holds_profile(&self) -> ProfileLease {
        match opencode_storage::holds_profile() {
            Some(true) => ProfileLease::Held,
            Some(false) => ProfileLease::NotHeld,
            None => ProfileLease::Unknown,
        }
    }

    fn preflight_external_url(&self, url: &str) -> Result<(), String> {
        if !browser_policy::is_safe_os_external_url(url) || !allowed_update_url(url) {
            return Err(format!("refusing unsafe external download URL: {url}"));
        }
        Ok(())
    }

    fn open_external_url(&self, url: &str) -> Result<ExternalOpen, String> {
        if harness_log::record("openExternal", &[("url", url)]) {
            Ok(ExternalOpen::Handled)
        } else {
            Ok(ExternalOpen::UseSystemDefault)
        }
    }

    fn format_error(&self, err: &str) -> String {
        format_apply_error(err)
    }
}
