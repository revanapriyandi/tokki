//! Membaca isi JWT untuk mengetahui pemilik dan masa berlaku. Tanda tangan tidak diperiksa di sini.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::Value;

pub fn claims(token: &str) -> Option<Value> {
    let body = token.split('.').nth(1)?.trim_end_matches('=');
    serde_json::from_slice(&URL_SAFE_NO_PAD.decode(body).ok()?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_claims_and_rejects_noise() {
        let token = format!("h.{}.s", URL_SAFE_NO_PAD.encode(r#"{"exp":5}"#));
        assert_eq!(claims(&token).unwrap()["exp"], 5);
        assert!(claims("bukan-token").is_none());
    }
}
