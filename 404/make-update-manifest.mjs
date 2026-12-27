// Genera y firma el manifiesto de actualizaciones (schema 1) de 404.chat a partir de los
// paquetes de package.ps1.
// Uso: node 404/make-update-manifest.mjs <carpeta con los paquetes> <version> [canal=stable] [notas]
// Deja <canal>.json junto a los paquetes; se sube todo a UPDATES_DIR del servidor (404.chat/update/).
//
// Firma con rune-update-sign (la propia herramienta de rune-update, compilada con
// --features manifest-sign). La semilla privada vive en secretos/update-signing-seed.b64
// (fuera del repositorio) y nunca pasa por la línea de comandos en claro: se lee del
// archivo con --key-file.
import { execFileSync } from "node:child_process"
import { existsSync, readdirSync, statSync } from "node:fs"
import { join, resolve } from "node:path"
import { fileURLToPath } from "node:url"

const here = fileURLToPath(new URL(".", import.meta.url))
const repoRoot = resolve(here, "..")

const [dir, version, channel = "stable", notes = ""] = process.argv.slice(2)
if (!dir || !version) throw new Error("uso: make-update-manifest.mjs <carpeta> <version> [canal] [notas]")

const BASE = process.env.UPDATE_BASE_URL ?? "https://404.chat/update"
const SEED_FILE = process.env.UPDATE_SIGNING_SEED_FILE ?? join(repoRoot, "secretos", "update-signing-seed.b64")
const SIGN_BIN = process.env.RUNE_UPDATE_SIGN_BIN ?? "rune-update-sign"
// Mismo app/artifact que exige el cliente (ver config.rs: cfg.app_slug + UPDATE_ARTIFACT).
const APP = "opencode-rune"
const ARTIFACT = "desktop"

if (!existsSync(SEED_FILE)) {
  throw new Error(
    `no encuentro la semilla de firma en ${SEED_FILE}. Genérala con ` +
      `"rune-update-sign keygen --out secretos/update-signing-seed.b64" y guárdala fuera del repo.`,
  )
}

const targets = []
for (const name of readdirSync(dir)) {
  const m = name.match(/^OpenCode-Rune-.+-windows-(x64|arm64)(-setup\.exe|\.tar\.zst|\.zip)$/)
  if (!m) continue
  const file = join(dir, name)
  const key = { ".tar.zst": `windows-${m[1]}-zst`, ".zip": `windows-${m[1]}`, "-setup.exe": `windows-${m[1]}-setup` }[m[2]]
  targets.push({ key, file, url: `${BASE}/${name}` })
}
if (!targets.some((t) => t.key === "windows-x64-zst" || t.key === "windows-arm64-zst")) {
  throw new Error("no hay .tar.zst en " + dir)
}

const sequence = String(Math.floor(Date.now() / 1000))
const args = [
  "manifest",
  "--app", APP,
  "--artifact", ARTIFACT,
  "--channel", channel,
  "--version", version,
  "--sequence", sequence,
  "--rollout", "100",
  "--key-file", SEED_FILE,
  "--out", join(dir, `${channel}.json`),
]
if (notes) args.push("--notes", notes)
for (const t of targets) args.push("--target", `${t.key}=${t.file}@${t.url}`)

execFileSync(SIGN_BIN, args, { stdio: "inherit" })
console.log(`${channel}.json firmado: ${targets.map((t) => t.key).join(", ")} (sequence=${sequence})`)
