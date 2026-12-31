<div align="center">

<img src="site/icon.svg" alt="" width="72" height="72">

# Tokki

**Know how much of your AI plan is left, before it runs out.**

A desktop app that tracks tokens, cost, and limits for Claude Code, Codex, Gemini CLI, and six more tools.<br>
It reads the logs already on your computer. No Tokki account, no Tokki server.

[![Latest release](https://img.shields.io/github/v/release/revanapriyandi/tokki?label=release)](https://github.com/revanapriyandi/tokki/releases/latest)
[![CI](https://github.com/revanapriyandi/tokki/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/revanapriyandi/tokki/actions/workflows/ci.yml)
[![MIT license](https://img.shields.io/github/license/revanapriyandi/tokki)](LICENSE)

[**Download**](https://github.com/revanapriyandi/tokki/releases/latest) ·
[Features](#features) ·
[Privacy](#privacy) ·
[Bahasa Indonesia](README.id.md)

</div>

![Overview of 30 days: tokens, value, and cache share, the share of each tool, tokens per day, and what is waiting for you](site/app.png)

[Watch the 23-second tour](https://github.com/revanapriyandi/tokki/blob/main/site/intro.mp4)

<sub>All screenshots use sample data.</sub>

## Install

| System | File |
|---|---|
| Windows 10 and 11 | `Tokki_<version>_x64-setup.exe` |
| macOS 11 or newer, Intel and Apple silicon | `Tokki_<version>_universal.dmg` |
| Linux, x64 | `.AppImage`, `.deb`, or `.rpm` |

Get the file from the [latest release](https://github.com/revanapriyandi/tokki/releases/latest). Checksums are in
`SHA256SUMS.txt`.

The installers are not signed yet, so your system shows a warning the first time. On Windows, choose
**More info**, then **Run anyway**. On macOS, open **System Settings > Privacy & Security** and choose
**Open Anyway**.

On first launch, Tokki reads your existing logs and asks which accounts it may check. Usage works even if you
approve none of them.

## Features

### Overview

Start with the numbers that matter: tokens, value at API prices, cache share, and requests, each compared with the
period before. Point at a tool to turn the globe to its cluster and dim the rest, or click it for its details. What needs
you is listed beside the chart: a limit about to run out, a new account to approve, or a budget you are about to pass.

Click a session to follow its context from start to finish, with each compaction marked. Below that, every model you used is listed with its tokens, cost, requests, and cache share. A timeline shows when each session worked in the last 24 hours and how many ran at once, next to what is left
of this month's budget. A year calendar shows your busiest days and streaks. A weekly report compares each finished week with the one before, and saves as an image. A full-screen yearly recap, told by the five mascots, sums it all up. Drag the globe to turn it, and point at a dot to see its project.

![A year of activity by day, and a weekly report with its largest projects and models](site/activity.png)

### Usage and cost

See tokens and their value at API prices by tool, model, project, session, day, or hour. Open any row for its cache
share, tokens per request, and savings. Tokki also points out unusual days, shows your busiest hours, compares the
month with a budget you set, for everything or per project, and exports any view to CSV.

### A forecast that learns your habits

A small model, trained on your computer from your own hourly and weekly pattern, estimates where today and this month
will end. In a backtest on real usage it missed by 33%, against 41% for a straight line. It appears after about three
weeks of use, and nothing leaves your computer.

### Limits and pace

![Limits for two accounts in use, with one predicted to run out before its reset](site/limits.png)

Each limit shows how much is used, when it resets, and whether your recent pace will last until then. Tokki
notifies you before a limit runs out and again when it resets.

### Context and memory

Search every Claude Code, Codex, Gemini CLI, Qwen Code, Pi, OpenCode, and Kilo Code conversation, then open the session.
Logs are only read when you search, and nothing in them is saved.

The bubble map shows where your tokens go: one group per tool, one bubble per project, model, session, or memory file, and
a line for the same work in several tools. Drag the bubbles around, or click one to open it. Press play to watch the map grow day by day.

See how full each recent session's context is, before the tool compacts it. The same tab lists the instructions and
memory your AI tools read, such as `CLAUDE.md`, `AGENTS.md`, and their memory folders. Open a row to read it, search
inside every file, or list the ones that are large, copied, or long unchanged. Tokki notifies you when a running session is
almost full. The files are only read, only on your computer.

### At a glance

<img src="site/preview.png" alt="Preview with today's tokens, hourly chart, tools, and models" width="300" align="right">

Keep today's tokens and the tools you are using right now in view without opening the app. Tokki tells them apart
from their logs, so several can be active at once:

- **Windows:** in the taskbar, next to the system icons
- **macOS:** in the menu bar
- **Linux:** beside the panel icon

Click the numbers for today's usage by hour, tool, and model, then click any row to open it in the app. On Linux, open it with **Quick look** in the icon menu.

It is off at first. Turn it on or off with `T`, from the tray menu, or under **Settings > Taskbar** (**General** on macOS and Linux).

<br clear="right">

### Several accounts

Choose which account Codex or Claude Code uses with one click. Tokki saves the current login first, so you can switch
back at any time. For Claude Code it replaces only the account and keeps your connector logins and settings.

Tokki never switches on its own, and not to get around a limit.

### Prices that stay current

Once a day, or whenever you press **Sync prices**, Tokki matches model prices with the public
[LiteLLM list](https://github.com/BerriAI/litellm). Prices are dated, so past usage keeps the price it had. Higher rates
for long prompts are applied to each request.

In **Settings > Model prices** you can set your own price for any model. Paste all four numbers at once or copy them from
a similar model, and Tokki moves on to the next model without a price.

### A desktop companion

![Don types on a laptop with the glass set down, Kage folds its arms, Mochi cheers, Oyen lounges, and Kiko hops](site/mascots.png)

Minimize Tokki and a 3D mascot takes its place. It relaxes when you have room, worries when you go too fast, panics
near the cap, and celebrates a reset. Pick a character, make one from your own image, or turn it off.

Each has its own name, temper, and way of moving: proud Don, quiet Kage, clingy Mochi, mischievous Oyen, and shy Kiko.
They type while your AI tools work, fall and land when you let go, and talk to you now and then. On Windows they also
climb onto other app windows, and you can ask them to tidy your desktop icons, open a desktop file, or minimize every
window. Tidying only moves icons around, and can be undone.

The mascot levels up from your active days and sessions, not from how many tokens you burn. Rewards are a ribbon, a party
hat, a graduation cap, a crown, and a spin.

The mascot reminds you too: to rest after a long stretch, to sleep, to charge a dying battery, to shut down a laptop that
never sleeps, of prayer times, and of anything you add yourself. It walks to the middle of the screen with the message.
Prayer times are calculated on your computer with the criteria of Indonesia's Ministry of Religious Affairs. When the
laptop is idle it grows and lies down in the middle of the screen, then leaves the moment you return. Breaks, laptop
condition, and lying about are Windows only.

Click the mascot to chat through Claude Code or Codex on your computer. By default it uses the one you used last, and only
accounts you have approved. Messages use that account's allowance. Change it or turn it off in Settings.

### Made for the keyboard

| Key | Action |
|---|---|
| `Ctrl+K` | Search commands and projects |
| `1` to `6` | Overview, Tokens, Cost, Limits, Connections, Context |
| `[` and `]` | Shorter or longer range |
| `R` | Read the logs again |
| `C` | Check all accounts |
| `N` | Connect an account |
| `E` | Export CSV |
| `M` | Show or hide the mascot |
| `T` | Show or hide usage in the taskbar |
| `U` | Check for updates (Windows) |
| `,` | Settings |
| `?` | All shortcuts |

The interface is available in English and Indonesian, with light and dark themes.

## Privacy

- **Conversations are never stored.** The local database holds numbers, model names, project folders, session IDs,
  and account names.
- **Logs are opened read-only.** Tokki changes another tool's login only when you choose a different account for it.
- **Memory files stay where they are.** Tokki lists them and shows one when you open it, without saving or sending it.
- **No account is checked online without your approval.** Each login is sent only to its own provider.
- **The mascot only reads where other windows are,** never their titles or contents. Desktop icon names are read when you
  open its list of commands, and are not sent anywhere.
- **AI chat runs only when you send a message.** Your message, the hour, which tools are working, and your highest limit
  go to that provider through its official CLI. The conversation is not saved. New AI greetings, once a day, are off by
  default.
- **Weather for the mascot is off by default.** If you turn it on, your chosen city's position goes to open-meteo.com once
  an hour.
- **API keys stay in your system's vault:** Windows Credential Manager, macOS Keychain, or Secret Service.
- **Two other requests:** Tokki asks GitHub for its latest version every 4 hours and for the price list once a day.
  You can turn each off.

Tokki keeps its data in `%APPDATA%\Tokki`, `~/Library/Application Support/Tokki`, or `~/.config/Tokki`.

## Supported tools

| Tool | Usage | Limits | Read from |
|---|:---:|:---:|---|
| Claude Code | ✓ | ✓ | `~/.claude/projects` |
| Codex | ✓ | ✓ | `~/.codex/sessions` |
| Copilot CLI | ✓ | ✓ | `~/.copilot/session-store.db`, and GitHub for limits |
| Gemini CLI | ✓ | | `~/.gemini/tmp` |
| Qwen Code | ✓ | | `~/.qwen/projects` |
| OpenCode | ✓ | | `~/.local/share/opencode/opencode.db` |
| Kilo Code | ✓ | | `~/.local/share/kilo/kilo.db` |
| Hermes | ✓ | | `state.db` in the Hermes folder |
| Pi | ✓ | | `~/.pi/agent/sessions` |
| Antigravity Tools | | ✓ | `~/.antigravity_tools/accounts` |

**API keys** for OpenAI, Anthropic, Gemini, DeepSeek, OpenRouter, xAI, Mistral, Groq, Kimi, Kimi Code, Z.ai, MiniMax,
Qwen, Cohere, Together, Fireworks, Cerebras, and Hugging Face can be connected to confirm they still work. So can any
other API that follows OpenAI's, and local servers such as OmniRoute, 9router, LiteLLM, LM Studio, Ollama, and Jan.

- **Limits:** Kimi Code, Z.ai, and MiniMax plans, and OpenRouter keys with a spending limit.
- **Balance:** OpenRouter, DeepSeek, Kimi, and MiniMax pay-as-you-go keys.

Gemini subscription limits are not read, because Google does not allow other apps to use a Gemini CLI login.

### Adding more accounts

Tokki finds Claude Code, Codex, Codex Switcher, and Antigravity Tools accounts by itself. Add others from
**Connections > Connect an account**:

- **GitHub**, for Copilot premium credits. You approve a one-time code on github.com. Tokki asks for no scopes, so it
  cannot open your repositories.
- **Browser login (OAuth)** for Codex and Claude Code. Tokki runs their official login in a separate folder, so your
  main account stays signed in.
- **Login file.** Pick an `auth.json` or `.credentials.json` from another folder.
- **API key.**

<details>
<summary><strong>How account checks work</strong></summary>

<br>

- One account at a time: every 60 minutes per account by default, with 60 seconds between accounts.
- Accounts that do not change are checked less often, up to eight times the interval.
- No automatic request is made when the local logs already hold a fresh limit.
- `429` follows `Retry-After`. `401` or `403` stops checks until a new login appears.
- Tokki identifies itself as `Tokki/<version>` and never renews logins that belong to other tools.
- The limit endpoints of Claude, Codex, and Copilot are not officially documented, so they may change. API keys use
  documented endpoints only.

</details>

## Good to know

- Cost is the value at API prices, not your subscription bill. You can set your own price for unknown models.
- Close open sessions before you switch accounts. They can write their old login back.
- CC Switch and Claude Code Router pass on requests that Claude Code and Codex already log, so they are not counted
  again.
- Hermes stores totals per session, so its long-prompt rates cannot be applied.
- Logs do not record which account was used, so usage is split by tool, not by account.
- On macOS, Claude Code keeps its login in Keychain, which Tokki does not read yet. Usage still works.
- A Claude Code login made through Tokki lasts a few hours before you need to sign in again.
- Taskbar text appears on the main monitor only, and not on a vertical taskbar.
- On Linux, the panel must support AppIndicator. GNOME needs an extension for it.
- Pausing checks on a metered connection works only on Windows.
- On Windows, Tokki draws its own windows without WebView2: about 4 MB of memory in the tray, 7 MB with the preview
  open, and 20 MB with the main window open.
- Automatic updates are off by default and work only for copies set up by the Windows installer. The installer is matched
  with the checksum of its GitHub release, but it is not signed yet.
- On Windows, Tokki uses about 40 MB in total while the mascot is on screen, drawn with Direct3D 11. On macOS and Linux
  the mascot runs in a web view, which needs more. Turned off, it uses nothing.

## Development

Built with [Tauri 2](https://v2.tauri.app), Rust, React, and SQLite. You need Node.js 22.18 or newer, stable Rust, and
the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system.

```sh
npm install
npm run app      # development
npm run check    # formatting, lint, types, and tests
npm run bundle   # installer in src-tauri/target/release/bundle
```

Bug reports and ideas are welcome in [Issues](https://github.com/revanapriyandi/tokki/issues). Read
[CONTRIBUTING.md](CONTRIBUTING.md) before a larger change, and [SECURITY.md](SECURITY.md) to report a vulnerability.

## License

[MIT](LICENSE). The name joins *tok* from token with *tokki*, Korean for rabbit.
