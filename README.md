# Tokki

[Bahasa Indonesia](README.id.md)

A desktop meter for your AI accounts: token usage, API-equivalent cost, remaining limits, and connection
status, read from the logs already on your computer. Built with Tauri 2 (Rust), React, and SQLite.
The name joins *tok* from token with *tokki*, Korean for rabbit.

[Download for Windows, macOS, or Linux](https://github.com/revanapriyandi/tokki/releases/latest)

![Tokki showing tokens per day, with sample data](site/app.png)

## What it reads

| Source | Location | Used for |
|---|---|---|
| Claude Code | `~/.claude/projects` | usage |
| Codex | `~/.codex/sessions` (`.jsonl`, `.jsonl.zst`) | usage and limits |
| OpenCode | `~/.local/share/opencode/opencode.db` | usage |
| Copilot CLI | `~/.copilot/session-store.db` | usage |
| Claude, Codex, and Codex Switcher logins | their own login files | accounts and limit checks |
| Antigravity Tools | `~/.antigravity_tools/accounts` | accounts and stored limits |

Every source is opened read-only. Tokki keeps its own data in `%APPDATA%\Tokki`,
`~/Library/Application Support/Tokki`, or `~/.config/Tokki`. The database holds numbers, model names,
project folders, session IDs, and account identities. It never holds conversations or login tokens.

## What you can do

- Follow tokens and cost by tool, model, project, session, day, or hour.
- See every limit with its recent pace and when it is likely to run out.
- Find your busiest hours and compare the month with a budget.
- Get a notification before a limit runs out.
- Do everything from the keyboard: `Ctrl+K` searches commands and projects.
- Export any view to CSV.
- Open the details of any model, project, session, or account, or filter the list by keyword.

## In the taskbar and menu bar

Turn on **Show usage in the taskbar** in Settings to see today's tokens and your highest limit without opening
Tokki. The numbers sit left of the system icons on Windows, in the menu bar on macOS, and beside the panel icon on
Linux. Click them for a preview: usage by hour, tool, and model, plus remaining limits. On Linux, open the preview
from the icon menu with **Quick look**.

## A companion on your desktop

![Five Tokki mascots: boss cat, cool cat, cute cat, meme cat, and rabbit](site/mascots.png)

Minimize Tokki and a small 3D mascot takes its place on top of your other windows. Its mood follows your
accounts: relaxed with room to spare, worried when you use a limit too fast, panicked near the cap, sad when it is
gone, happy after a reset, and angry when a login needs you. The boss cat's glass shows how much is left.

Click it for details, pet it, or drag it anywhere. In Settings you can pick the character, color, size, and the
account it follows, stop it from walking around, or make your own 3D sticker from an image. It uses about 220 MB
while it is on screen, and nothing when turned off.

## Connecting accounts

Accounts found automatically are only checked after you approve them. You can add others with:

- **GitHub**, to read your Copilot premium credits. You approve Tokki with a one-time code on github.com. It asks
  for no scopes, so it cannot open your repositories.
- **The official login.** Tokki runs `codex login` or `claude auth login` in a separate folder, so your main
  account stays signed in.
- **A login file.** Pick an `auth.json` or `.credentials.json` from another folder.
- **An API key** for OpenAI, Anthropic, Gemini, OpenRouter, or DeepSeek, stored in Windows Credential Manager,
  macOS Keychain, or Secret Service.

## How accounts are checked

- Limits come from `api.anthropic.com` and `chatgpt.com`, using that account's own login. Neither endpoint is
  officially documented, so their format may change. The same is true of the Copilot quota at `api.github.com`. API keys only use documented endpoints.
- One account at a time. The default is 60 minutes per account with 60 seconds between accounts.
- Accounts that do not change are checked less often, up to eight times the interval.
- If a fresh limit is already in the local logs, no request is made.
- `429` follows `Retry-After`. `401` or `403` stops checks until a new login appears.
- Tokki identifies itself as `Tokki/<version>`. It does not renew logins that belong to other tools or switch accounts for you.

## Known limits

- Cost is the value at API prices, not your subscription bill.
- Logs do not record which account was used, so usage is split by tool, not by account.
- On macOS, Claude Code keeps its login in Keychain, which Tokki does not read yet. Usage still works.
- A Claude Code login made through Tokki lasts a few hours before you need to sign in again.
- Taskbar text appears only on the main monitor, and not on a vertical taskbar. On Linux the panel must support
  AppIndicator, which GNOME provides through an extension.
- Metered connection detection only works on Windows.
- Once a day Tokki asks GitHub for the latest version. You can turn this off in Settings.
- Installers are not signed yet, so Windows and macOS show a warning the first time.
- Prices in `src-tauri/src/usage/prices.json` come from the LiteLLM list as of 28 December 2026.

## Development

You need Node.js 22.18 or newer, stable Rust, and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system.

```sh
npm install
npm run app      # development
npm run check    # formatting, lint, types, and tests
npm run bundle   # installer in src-tauri/target/release/bundle
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for tests against the real app and for releases.

## License

[MIT](LICENSE)
