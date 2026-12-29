//! Meminta WebView2 melepas memori selama jendelanya diperkecil. Isinya tetap ada saat dibuka lagi.

use tauri::{AppHandle, Manager};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
    ICoreWebView2_19,
};
use windows_core::Interface;

use crate::tray;

pub fn sync(app: &AppHandle) {
    let Some(window) = app.get_webview_window(tray::MAIN) else { return };
    let level = if window.is_minimized().unwrap_or(false) {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
    } else {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
    };
    // Versi WebView2 yang lama belum mengenal permintaan ini, dan itu tidak apa-apa.
    window
        .with_webview(move |webview| unsafe {
            if let Ok(core) =
                webview.controller().CoreWebView2().and_then(|core| core.cast::<ICoreWebView2_19>())
            {
                core.SetMemoryUsageTargetLevel(level).ok();
            }
        })
        .ok();
}
