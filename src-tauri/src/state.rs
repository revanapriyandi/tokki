//! Keadaan bersama antara jendela, pemindai, dan pemeriksa akun.

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::mpsc::Sender;

use crate::accounts::checker::Request;
use crate::accounts::github::DeviceCode;
use crate::sources::Progress;

pub const USAGE_CHANGED: &str = "usage-changed";
pub const ACCOUNTS_CHANGED: &str = "accounts-changed";
pub const UPDATE_FOUND: &str = "update-found";
pub const SETTINGS_CHANGED: &str = "settings-changed";
pub const SCAN_PROGRESS: &str = "scan-progress";

pub struct AppState {
    pub database: PathBuf,
    pub progress: Mutex<Progress>,
    pub rescan: Sender<()>,
    pub check: Sender<Request>,
    /// Kode login GitHub yang sedang ditunggu. Kosong setelah selesai atau dibatalkan.
    pub github: Mutex<Option<DeviceCode>>,
}
