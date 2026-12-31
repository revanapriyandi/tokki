//! Tokki yang dipasang dari Microsoft Store. Windows memberinya identitas paket: pembaruannya diurus Store,
//! dan autostart, notifikasi, serta folder datanya lewat jalur milik paket.

use std::path::PathBuf;
use std::sync::OnceLock;

use windows::ApplicationModel::Activation::ActivationKind;
use windows::ApplicationModel::{AppInstance, Package, StartupTask, StartupTaskState};
use windows::Data::Xml::Dom::IXmlNodeSerializer;
use windows::Storage::ApplicationData;
use windows::UI::Notifications::{
    NotificationSetting, ToastNotification, ToastNotificationManager, ToastTemplateType,
};
use windows::core::{HSTRING, Interface, Result, h};

/// Sama dengan `TaskId` di `store/AppxManifest.xml`.
const STARTUP: &HSTRING = h!("TokkiStartup");

pub fn packaged() -> bool {
    static PACKAGED: OnceLock<bool> = OnceLock::new();
    *PACKAGED.get_or_init(|| Package::Current().is_ok())
}

/// Folder data milik paket. AppData biasa dialihkan Windows, sehingga foldernya tidak bisa dibuka dari Explorer.
pub fn data_dir() -> Option<PathBuf> {
    let path = || ApplicationData::Current()?.LocalFolder()?.Path();
    packaged().then(path)?.ok().map(|path| PathBuf::from(path.to_os_string()))
}

pub fn startup() -> Result<StartupTaskState> {
    StartupTask::GetAsync(STARTUP)?.join()?.State()
}

pub fn set_startup(enabled: bool) -> Result<()> {
    let task = StartupTask::GetAsync(STARTUP)?.join()?;
    if enabled { task.RequestEnableAsync()?.join().map(drop) } else { task.Disable() }
}

/// Dibuka oleh Windows saat masuk, bukan oleh pengguna.
pub fn started_by_windows() -> bool {
    let kind = || AppInstance::GetActivatedEventArgs()?.Kind();
    packaged() && kind().is_ok_and(|kind| kind == ActivationKind::StartupTask)
}

pub fn notification_setting() -> Result<NotificationSetting> {
    ToastNotificationManager::CreateToastNotifier()?.Setting()
}

pub fn notify(title: &str, body: &str) -> Result<()> {
    let content = ToastNotificationManager::GetTemplateContent(ToastTemplateType::ToastText02)?;
    let lines = content.GetElementsByTagName(h!("text"))?;
    for (index, text) in [title, body].into_iter().enumerate() {
        lines.Item(index as u32)?.cast::<IXmlNodeSerializer>()?.SetInnerText(&HSTRING::from(text))?;
    }
    let toast = ToastNotification::CreateToastNotification(&content)?;
    ToastNotificationManager::CreateToastNotifier()?.Show(&toast)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dijalankan di dalam paket yang terdaftar lewat `Invoke-CommandInDesktopPackage`.
    #[test]
    #[ignore = "perlu identitas paket"]
    fn a_package_has_its_own_folder_and_startup() {
        assert!(packaged());
        let folder = data_dir().unwrap();
        assert!(folder.ends_with("LocalState") && folder.exists());
        std::fs::write(folder.join("uji"), "").unwrap();
        assert_eq!(startup().unwrap(), StartupTaskState::Disabled);
        set_startup(true).unwrap();
        assert_eq!(startup().unwrap(), StartupTaskState::Enabled);
        set_startup(false).unwrap();
        assert_eq!(startup().unwrap(), StartupTaskState::Disabled);
        assert!(notification_setting().is_ok());
        assert!(!started_by_windows());
    }

    #[test]
    fn a_plain_program_is_not_a_package() {
        assert!(!packaged() && data_dir().is_none() && !started_by_windows());
    }
}
