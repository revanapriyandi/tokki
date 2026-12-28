# Contributing

Open an issue before a large change. Keep files small and focused on one job. Code comments and UI text are
written in Indonesian first; every UI string also needs an English version in `src/i18n/en.ts`.

## Checks

`npm run check` runs what CI runs. Two rules matter most here:

- Never log, store, or display a credential. `AccountView` is the only account shape the interface receives.
- Never send a request for an account the user has not approved. That rule lives in `accounts/policy.rs`.

## Testing the real app (Windows)

```powershell
$env:METERAN_DATA_DIR = "$env:TEMP\meteran-test"
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=9333"
.\src-tauri\target\release\meteran.exe --hidden
```

Then, with an empty data folder, run `node scripts/connect.mjs`, `node scripts/interact.mjs`, and
`node scripts/drive.mjs shots`. They use the accounts on your computer and send a few limit checks.

To compare indexing speed and totals against your own logs:

```sh
METERAN_SCAN_DB=/tmp/scan.db cargo test --release real_logs -- --ignored --nocapture
```

## Releases

Set the same version in `package.json`, `src-tauri/Cargo.toml`, and `src-tauri/tauri.conf.json`, then push a tag
such as `v0.1.0`. GitHub Actions builds every system and publishes the release. Cloudflare checks each push and
deploys the download page in `site/`.
