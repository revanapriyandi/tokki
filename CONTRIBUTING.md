# Contributing

Open an issue before a large change. Keep files small and focused on one job. Code comments and UI text are
written in Indonesian first; every UI string also needs an English version in `src/i18n/en.json`.

## Checks

`npm run check` runs what CI runs. Two rules matter most here:

- Never log, store, or display a credential. `AccountView` is the only account shape the interface receives.
- Never send a request for an account the user has not approved. That rule lives in `accounts/policy.rs`.

## Two interfaces

On Windows the interface is drawn directly with Win32 and GDI (`src-tauri/src/native`), because WebView2 alone needs
about 80 MB. macOS and Linux use the web interface in `src`. Both read the same
texts and call the same commands in `src-tauri/src/commands.rs`, so a new feature needs a screen in each.

- `native/canvas.rs` draws shapes, icons, and text. `native/ui.rs` handles input, focus, scrolling, and widgets.
- `native/app` holds the screens. A screen reads `State` and leaves a `Command`; `work.rs` runs it on another thread.
- Every widget registers a node with a name, which `access.rs` hands to screen readers.

- `native/mascot` draws the 3D mascot with Direct3D 11. Its models come from `src/mascot/scene`: after changing a shape or
  a color there, run `node scripts/export-mascots.mjs`. Movement (`motion.rs`) and faces (`face.rs`) are written twice,
  so change them in both places. After editing `gpu.hlsl`, run `cargo test rebuild_shaders -- --ignored`.

`cargo test native::` uses the whole window with sample data, without a screen. To look at every screen:

```sh
TOKKI_SHOTS=/some/folder cargo test draws_every_screen -- --ignored
TOKKI_PICTURES=/some/folder cargo test mascot::tests
```

The README and download page pictures in `site/` are drawn the same way. After a visible change, refresh them on Windows
with `cargo test --lib draws_the_site -- --ignored`.

`native/stage` is the full-screen show: the Windows installer runs it as `tokki.exe --setup`, and it opens each new version
once. NSIS still installs the files behind it (`installer/hooks.nsh`), and its own pages appear only when the show
cannot start. After editing `stage.hlsl`, run `cargo test rebuild_shaders -- --ignored`.

The tour comes from the Remotion project in `video`:

```sh
cargo test --lib films_for_the_video -- --ignored
cd video && npm install && npm run video && npm run poster
```

## Testing the real app (Windows)

```powershell
$env:TOKKI_DATA_DIR = "$env:TEMP\tokki-test"
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=9333"
$env:TOKKI_TEST_WINDOW = "1"
.\src-tauri\target\release\tokki.exe --hidden
```

`powershell -File scripts/window.ps1` drives the native window through UI Automation, the same way a screen reader
does. The `.mjs` scripts below drive the web interface instead, so start the app with `TOKKI_TEST_WINDOW` set to `web`.

With an empty data folder, run `node scripts/connect.mjs`, `node scripts/interact.mjs`, and
`node scripts/drive.mjs shots`. They use the accounts on your computer and send a few limit checks.

`node scripts/features.mjs` covers the command palette, sessions, and budget. `node scripts/glance.mjs`
covers the taskbar text, the preview, row details, and filters.

For the mascot, set it to appear when Tokki is closed and start the app without `TOKKI_TEST_WINDOW`, then run
`powershell -File scripts/mascot.ps1`. To test the web mascot on Windows, set `TOKKI_TEST_WINDOW` to `web` and run
`node scripts/mascot.mjs`.

`node scripts/accounts.mjs` covers account switching, live tool detection, and sync. It creates its own home folder with
fake logins and refuses to run against real ones; its header shows how.

Before a release, refresh the built-in prices from `src-tauri`:

```sh
TOKKI_PRICES=src/usage/prices.json cargo test live_price_list -- --ignored
```

To check that the forecast still beats a straight line on your own usage:

```sh
TOKKI_SCAN_DB=/tmp/scan.db cargo test backtest -- --ignored --nocapture
```

To compare indexing speed and totals against your own logs:

```sh
TOKKI_SCAN_DB=/tmp/scan.db cargo test --release real_logs -- --ignored --nocapture
```

## Releases

Set the same version in `package.json`, `src-tauri/Cargo.toml`, and `src-tauri/tauri.conf.json`, then push to
`main`. Once CI passes on every system and Cloudflare has deployed that commit, `release.yml` creates the tag,
builds the installers, and publishes them with checksums. Nobody needs to create a tag by hand.

### Microsoft Store

The Store has its own package, signed by Microsoft. It does not look for updates on GitHub, because the Store installs
them. After the release is published, build the package on Windows and upload it in Partner Center:

```powershell
npx tauri build --no-bundle
powershell -ExecutionPolicy Bypass -File scripts/msix.ps1
```
