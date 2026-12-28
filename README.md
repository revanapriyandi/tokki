# Meteran

[Bahasa Indonesia](README.id.md)

A desktop meter for your AI accounts: token usage, API-equivalent cost, remaining limits, and connection
status, read from the logs already on your computer. Built with Tauri 2 (Rust), React, and SQLite.
*Meteran* is Indonesian for the meter on your wall.

[Download for Windows, macOS, or Linux](https://github.com/revanapriyandi/meteran/releases/latest)

![Meteran showing tokens per day, with sample data](site/app.png)

## What it reads

| Source | Location | Used for |
|---|---|---|
| Claude Code | `~/.claude/projects` | usage |
| Codex | `~/.codex/sessions` (`.jsonl`, `.jsonl.zst`) | usage and limits |
| OpenCode | `~/.local/share/opencode/opencode.db` | usage |
| Copilot CLI | `~/.copilot/session-store.db` | usage |
| Claude, Codex, and Codex Switcher logins | their own login files | accounts and limit checks |
| Antigravity Tools | `~/.antigravity_tools/accounts` | accounts and stored limits |

Every source is opened read-only. Meteran keeps its own data in `%APPDATA%\Meteran`,
`~/Library/Application Support/Meteran`, or `~/.config/Meteran`. The database holds numbers, model names,
project folders, session IDs, and account identities. It never holds conversations or login tokens.

## Connecting accounts

Accounts found automatically are only checked after you approve them. You can add others with:

- **The official login.** Meteran runs `codex login` or `claude auth login` in a separate folder, so your main
  account stays signed in.
- **A login file.** Pick an `auth.json` or `.credentials.json` from another folder.
- **An API key** for OpenAI, Anthropic, Gemini, OpenRouter, or DeepSeek, stored in Windows Credential Manager,
  macOS Keychain, or Secret Service.

## How accounts are checked

- Limits come from `api.anthropic.com` and `chatgpt.com`, using that account's own login. Neither endpoint is
  officially documented, so their format may change. API keys only use documented endpoints.
- One account at a time. The default is 60 minutes per account with 60 seconds between accounts.
- Accounts that do not change are checked less often, up to eight times the interval.
- If a fresh limit is already in the local logs, no request is made.
- `429` follows `Retry-After`. `401` or `403` stops checks until a new login appears.
- Meteran identifies itself as `Meteran/<version>`. It does not renew logins or switch accounts for you.

## Known limits

- Cost is the value at API prices, not your subscription bill.
- Logs do not record which account was used, so usage is split by tool, not by account.
- On macOS, Claude Code keeps its login in Keychain, which Meteran does not read yet. Usage still works.
- A Claude Code login made through Meteran lasts a few hours before you need to sign in again.
- Metered connection detection only works on Windows.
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
