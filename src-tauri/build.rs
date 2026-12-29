fn main() {
    // Tanpa manifest ini Windows menolak jendela transparan di dalam taskbar.
    let windows = tauri_build::WindowsAttributes::new().app_manifest(include_str!("windows.manifest"));
    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(windows))
        .expect("build Tauri gagal");
}
