//! Kunci API di brankas kredensial sistem: Windows Credential Manager, Keychain, atau Secret Service.

use keyring::{Entry, Result};

const SERVICE: &str = "Meteran";

pub fn save(id: &str, key: &str) -> Result<()> {
    Entry::new(SERVICE, id)?.set_password(key)
}

pub fn read(id: &str) -> Option<String> {
    Entry::new(SERVICE, id).ok()?.get_password().ok()
}

pub fn remove(id: &str) -> Result<()> {
    match Entry::new(SERVICE, id)?.delete_credential() {
        Err(keyring::Error::NoEntry) => Ok(()),
        result => result,
    }
}
