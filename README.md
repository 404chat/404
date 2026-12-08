<p align="center">
  <img src="assets/banner.svg" alt="404 — AI coding agent for 404.chat" width="100%">
</p>

<p align="center">
  <a href="../../releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/404chat/404?style=for-the-badge&color=ff2a40&labelColor=0f0f13&label=release"></a>
  <img alt="Platforms" src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux-ff2a40?style=for-the-badge&labelColor=0f0f13">
  <img alt="Models" src="https://img.shields.io/badge/models-uncensored-ff2a40?style=for-the-badge&labelColor=0f0f13">
  <a href="https://404.chat"><img alt="404.chat" src="https://img.shields.io/badge/404.chat-open-ff2a40?style=for-the-badge&labelColor=0f0f13"></a>
</p>

<p align="center">
  <b>English</b> · <a href="README.es.md">Español</a> ·
  <a href="docs/usage.md">Usage guide</a> ·
  <a href="https://docs.404.chat">API docs</a> ·
  <a href="SECURITY.md">Security</a>
</p>

---

## What is 404

**404** is a desktop and terminal agent that reads, writes, edits and runs code on your machine. It is built to work directly with your [404.chat](https://404.chat) account: one provider, one fixed endpoint, and a live list of every model you can use.

404.chat serves **uncensored models**. The app adds no moderation layer between you and the model, and it never rewrites or blocks a prompt.

| | |
|---|---|
| **Sign in, don't paste** | Log in with your 404.chat username and password. No API key to copy, which is handy on virtual machines without a clipboard. An `sk-404-…` key still works. |
| **Your balance, your models** | The app uses the balance of your account and lists the models of your plan live. New models appear without updating. |
| **Pay per token** | Prepaid balance in euros, exact billing per request. No subscription. |
| **Full agent** | Projects, sessions, tools, MCP servers, skills, plugins, terminal, worktrees, browser pane and Chrome extension for browser control. |
| **Independent** | Own install folder, data directory, service port and link scheme. It runs next to any other tool without sharing settings. |

## Install

### Windows 10/11 (x64)

```powershell
irm https://raw.githubusercontent.com/404chat/404/main/install.ps1 | iex
```

Or download `404-win-x64.exe` from [Releases](../../releases/latest) and run it.

> [!NOTE]
> The installer is not code-signed yet, so Windows SmartScreen may show *"Windows protected your PC"*. Choose **More info → Run anyway**. Verify the download with the checksum below if you want to be sure.

### Linux (x86_64)

```bash
curl -fsSL https://raw.githubusercontent.com/404chat/404/main/install.sh | bash
```

Or pick the package that fits your distribution from [Releases](../../releases/latest):

| Format | File | Install |
|---|---|---|
| AppImage | `404-linux-x86_64.AppImage` | `chmod +x 404-linux-x86_64.AppImage && ./404-linux-x86_64.AppImage` |
| Debian / Ubuntu | `404-linux-amd64.deb` | `sudo apt install ./404-linux-amd64.deb` |
| Fedora / openSUSE | `404-linux-x86_64.rpm` | `sudo dnf install ./404-linux-x86_64.rpm` |

### Verify your download

Every release ships a `SHA256SUMS` file. The install scripts check it automatically. To check by hand:

```powershell
# Windows
(Get-FileHash 404-win-x64.exe -Algorithm SHA256).Hash.ToLower()
```

```bash
# Linux
sha256sum -c --ignore-missing SHA256SUMS
```

The value must match the line for your file in `SHA256SUMS`.

### Install a specific version

```powershell
$env:N404_VERSION = '0.1.3'; irm https://raw.githubusercontent.com/404chat/404/main/install.ps1 | iex
```

```bash
N404_VERSION=0.1.3 curl -fsSL https://raw.githubusercontent.com/404chat/404/main/install.sh | bash
```

## First run

1. Open **404**.
2. Go to **Settings → Providers → 404 → Connect**.
3. Enter your 404.chat **username and password** (or paste an API key).
4. Pick a model from the model selector and start working.

No account yet? Create one at **[404.chat](https://404.chat)** — a username and a password are enough — and top up your balance there. The complete walkthrough is in the [usage guide](docs/usage.md).

## Uninstall

- **Windows**: Settings → Apps → *404* → Uninstall.
- **Linux**: `sudo apt remove 404` / `sudo dnf remove 404`, or delete `~/.local/bin/404`.

Your sessions live in a separate data folder (`%APPDATA%\chat.404.desktop` on Windows, `~/.config/chat.404.desktop` on Linux); delete it too for a clean removal.

## Security

- The app talks only to `https://code.404.chat` over TLS.
- Your password is sent once, at sign-in, to exchange it for an API key tied to your device. The password is **not stored**; only the key is, in the app's data folder.
- Prompts and responses are not logged by 404.chat.
- You can revoke the device key at any time from your account at 404.chat.

Found a vulnerability? Read [SECURITY.md](SECURITY.md).

## Terms

Use of 404 and of the 404.chat service is governed by the [Terms of Service](https://404.chat/terms), the [Privacy Policy](https://404.chat/privacy) and the [Cookie Policy](https://404.chat/cookies). You are responsible for what you generate and run.

Third-party software included in 404 is listed in [NOTICE](NOTICE).

---

<p align="center"><sub>© 2026 404.chat · <a href="https://404.chat">404.chat</a> · <a href="https://x.com/404chat">@404chat</a></sub></p>

