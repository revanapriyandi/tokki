//! Izin yang diatur Windows untuk Tokki. Hanya dibaca; mengubahnya tetap di Pengaturan Windows.

use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;
use windows::ApplicationModel::StartupTaskState;
use windows::UI::Notifications::{NotificationSetting, ToastNotificationManager};
use windows::core::HSTRING;
use windows_registry::CURRENT_USER;

use crate::store;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Access {
    Allowed,
    Blocked,
    /// Dikunci pengelola komputer.
    Policy,
    /// Belum dinyalakan di Tokki sendiri.
    Off,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Permissions {
    pub notifications: Access,
    pub startup: Access,
    /// Ikonnya selalu tampil di dekat jam, bukan di balik panah.
    pub tray: Access,
}

/// Halaman Pengaturan Windows. Alamatnya tetap, jadi antarmuka tidak bisa membuka hal lain.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Page {
    Notifications,
    Startup,
    Taskbar,
}

impl Page {
    pub fn address(self) -> &'static str {
        match self {
            Self::Notifications => "ms-settings:notifications",
            Self::Startup => "ms-settings:startupapps",
            Self::Taskbar => "ms-settings:taskbar",
        }
    }
}

pub fn read(app: &AppHandle) -> Permissions {
    Permissions {
        notifications: notifications(&app.config().identifier),
        startup: startup(app),
        tray: tray_icon().unwrap_or(Access::Unknown),
    }
}

fn notifications(identifier: &str) -> Access {
    let setting = if store::packaged() {
        store::notification_setting()
    } else {
        ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(identifier))
            .and_then(|notifier| notifier.Setting())
    };
    match setting {
        Ok(NotificationSetting::Enabled) => Access::Allowed,
        Ok(NotificationSetting::DisabledByGroupPolicy) => Access::Policy,
        Ok(NotificationSetting::DisabledForApplication | NotificationSetting::DisabledForUser) => {
            Access::Blocked
        }
        // Windows baru mengenal Tokki setelah notifikasi pertamanya.
        _ => Access::Unknown,
    }
}

pub fn startup(app: &AppHandle) -> Access {
    if store::packaged() {
        return match store::startup() {
            Ok(StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy) => Access::Allowed,
            Ok(StartupTaskState::DisabledByUser) => Access::Blocked,
            Ok(StartupTaskState::DisabledByPolicy) => Access::Policy,
            Ok(_) => Access::Off,
            Err(_) => Access::Unknown,
        };
    }
    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    if app.autolaunch().is_enabled().unwrap_or(false) {
        return Access::Allowed;
    }
    // Masih terdaftar tetapi tidak aktif berarti dimatikan di Pengaturan atau Pengelola Tugas.
    let name = &app.package_info().name;
    let registered = CURRENT_USER.open(RUN).and_then(|key| key.get_string(name)).is_ok();
    if registered { Access::Blocked } else { Access::Off }
}

/// Windows 11 mencatat pilihan ini untuk setiap program yang pernah menampilkan ikon.
fn tray_icon() -> Option<Access> {
    let icons = CURRENT_USER.open(r"Control Panel\NotifyIconSettings").ok()?;
    let program = std::env::current_exe().ok()?;
    let program = program.file_name()?.to_string_lossy().to_lowercase();
    icons.keys().ok()?.find_map(|name| {
        let icon = icons.open(name).ok()?;
        let path = icon.get_string("ExecutablePath").ok()?.to_lowercase();
        path.ends_with(&format!("\\{program}")).then(|| match icon.get_u32("IsPromoted") {
            Ok(1) => Access::Allowed,
            _ => Access::Blocked,
        })
    })
}
