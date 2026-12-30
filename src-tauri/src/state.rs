//! Keadaan bersama antara jendela, pemindai, dan pemeriksa akun.

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::mpsc::Sender;

use serde::{Deserialize, Serialize};

use crate::accounts::checker::Request;
use crate::accounts::github::DeviceCode;
use crate::accounts::login::Session;
use crate::sources::Progress;

pub const USAGE_CHANGED: &str = "usage-changed";
pub const ACCOUNTS_CHANGED: &str = "accounts-changed";
pub const UPDATE_FOUND: &str = "update-found";
pub const SETTINGS_CHANGED: &str = "settings-changed";
pub const MASCOT_CHANGED: &str = "mascot-changed";
/// Alamat halaman login, untuk disalin bila browser tidak terbuka.
pub const LOGIN_PAGE: &str = "login-page";
pub const NAVIGATE: &str = "navigate";
pub const SCAN_PROGRESS: &str = "scan-progress";

#[derive(Clone, Serialize, Deserialize)]
pub struct Destination {
    pub view: String,
    pub tool: Option<String>,
    /// Tanggal `YYYY-MM-DD` yang dibuka per jam.
    pub day: Option<String>,
}

pub struct AppState {
    pub database: PathBuf,
    pub progress: Mutex<Progress>,
    pub rescan: Sender<()>,
    pub check: Sender<Request>,
    /// Kode login GitHub yang sedang ditunggu. Kosong setelah selesai atau dibatalkan.
    pub github: Mutex<Option<DeviceCode>>,
    pub login: Session,
    /// Tampilan yang diminta dari pratinjau atau maskot, diambil jendela utama saat siap.
    pub destination: Mutex<Option<Destination>>,
}
