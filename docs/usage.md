# 404 usage guide

[English](usage.md) · [Español](usage.es.md) · [Back to README](../README.md)

## 1. Create your account

Go to [404.chat](https://404.chat) → **Create account**. A username and a strong password are enough: no email, no phone. Then top up your balance with crypto from your account page. Requests you cannot pay for are stopped before they run, so you never get a surprise bill.

## 2. Install 404

Follow the [install section](../README.md#install). Windows and Linux are supported.

## 3. Connect your account

1. Open 404 and go to **Settings → Providers**.
2. Under **404**, choose **Connect**.
3. Pick a sign-in method:

   | Method | When to use it |
   |---|---|
   | **Username and password** | The easy way. Type them by hand; nothing to copy. The app exchanges them for an API key tied to this device. |
   | **API key** | If you already created an `sk-404-…` key in your account. |

Your password is used once and never stored. If you sign in again on the same device, the previous device key is replaced.

## 4. Choose a model

Open the model selector in the prompt box. The list comes live from your account, with context size and capabilities (reasoning, tools, vision). You can also manage the list in **Settings → Models**.

Tip: pick a model with *tools* for coding agents; add *reasoning* for harder problems.

## 5. Work on a project

1. Open a project folder from the home screen.
2. Describe the task in the prompt box. 404 reads files, edits them and runs commands in your project.
3. Review the changes it proposes and keep the ones you like.

You can run several sessions per project, and use **Workspaces** to work on separate git worktrees at the same time.

## 6. Extend it

In **Settings → Extensions** you can add MCP servers, skills and plugins. The **Browser** page lets 404 work in your browser with your tabs and logins; install the Chrome extension from there to let it control Chrome.

## 7. Keep an eye on your balance

Each response shows its token usage and cost. Your current balance is always on your [404.chat account page](https://404.chat/account).

## Troubleshooting

| Problem | What to do |
|---|---|
| *Wrong username or password* | Use the credentials of 404.chat, not the email of another service. After several failures the sign-in is blocked for a few minutes. |
| *402 / insufficient balance* | Top up your balance at 404.chat. |
| *Model not listed* | Check your connection; the list refreshes every few minutes. Reconnect in Settings → Providers. |
| *Windows protected your PC* | The installer is not code-signed yet. **More info → Run anyway**, after checking the [checksum](../README.md#verify-your-download). |
| *Start fresh* | Disconnect the provider in Settings → Providers, or delete the data folder (see [Uninstall](../README.md#uninstall)). |

Need help? [@404chat](https://x.com/404chat).
