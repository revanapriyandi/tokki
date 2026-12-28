//! Akun GitHub Copilot lewat login perangkat resmi GitHub, tanpa kata sandi dan tanpa server.
//!
//! Aplikasi OAuth Tokki tidak meminta scope apa pun, jadi tokennya tidak bisa membuka repositori.

use std::time::Duration;

use chrono::{DateTime, Months};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ureq::Agent;

use super::policy::Outcome;
use super::{Account, Credential, Origin, probe, vault};
use crate::db::accounts::Limit;
use crate::db::connections::Connection;
use crate::paths::now_ms;
use crate::sources::COPILOT;

/// Bersifat publik menurut alur perangkat GitHub. Tidak ada secret yang menyertainya.
const CLIENT_ID: &str = "Ov23li0RNZoANtcHCbam";
const CODE_URL: &str = "https://github.com/login/device/code";
const TOKEN_URL: &str = "https://github.com/login/oauth/access_token";
const USER_URL: &str = "https://api.github.com/user";
/// Alamat yang dipakai Copilot sendiri. Tidak didokumentasikan, jadi formatnya bisa berubah.
const QUOTA_URL: &str = "https://api.github.com/copilot_internal/user";
pub const APPROVE_URL: &str = "https://github.com/login/device";
const GRANT: &str = "urn:ietf:params:oauth:grant-type:device_code";
/// Token diperbarui sebelum benar-benar habis supaya cek tidak gagal di tengah jalan.
const RENEW_BEFORE_MS: i64 = 5 * 60 * 1000;

#[derive(Debug, Clone, Deserialize)]
pub struct DeviceCode {
    device_code: String,
    pub user_code: String,
    expires_in: u64,
    interval: u64,
}

/// Disimpan utuh di brankas sistem, tidak pernah di database.
#[derive(Clone, Serialize, Deserialize)]
struct Login {
    access: String,
    refresh: Option<String>,
    expires_at: Option<i64>,
}

fn post(agent: &Agent, url: &str, form: &[(&str, &str)]) -> Option<Value> {
    let request = agent.post(url).header("Accept", "application/json");
    request.send_form(form.iter().copied()).ok()?.body_mut().read_json().ok()
}

fn get(agent: &Agent, url: &str, token: &str) -> Result<Value, Outcome> {
    let request = agent.get(url).header("Accept", "application/json");
    let response = request.header("Authorization", format!("Bearer {token}")).call();
    probe::read(response.map_err(|_| Outcome::Unreachable)?)
}

pub fn request_code(agent: &Agent) -> Result<DeviceCode, &'static str> {
    let body = post(agent, CODE_URL, &[("client_id", CLIENT_ID)]).ok_or("githubUnreachable")?;
    serde_json::from_value(body).map_err(|_| "githubUnreachable")
}

/// Menunggu persetujuan pengguna di GitHub. `still_wanted` bernilai salah saat pengguna membatalkan.
pub fn wait(
    agent: &Agent,
    code: &DeviceCode,
    still_wanted: impl Fn() -> bool,
) -> Result<Connection, &'static str> {
    let deadline = now_ms() + code.expires_in as i64 * 1000;
    let mut interval = code.interval.max(5);
    while now_ms() < deadline {
        for _ in 0..interval {
            std::thread::sleep(Duration::from_secs(1));
            if !still_wanted() {
                return Err("cancelled");
            }
        }
        let form = [("client_id", CLIENT_ID), ("device_code", &code.device_code), ("grant_type", GRANT)];
        // Internet yang putus sebentar tidak membatalkan login yang sedang ditunggu.
        let Some(body) = post(agent, TOKEN_URL, &form) else { continue };
        if let Some(login) = login_from(&body, now_ms()) {
            return finish(agent, &login);
        }
        match body["error"].as_str() {
            Some("authorization_pending") => {}
            Some("slow_down") => interval = body["interval"].as_u64().unwrap_or(interval + 5),
            Some("access_denied") => return Err("githubDenied"),
            _ => return Err("loginIncomplete"),
        }
    }
    Err("loginIncomplete")
}

fn finish(agent: &Agent, login: &Login) -> Result<Connection, &'static str> {
    let user = get(agent, USER_URL, &login.access).map_err(|_| "githubUnreachable")?;
    let name = user["login"].as_str().ok_or("githubUnreachable")?;
    let connection = Connection {
        id: format!("{COPILOT}:{name}"),
        tool: COPILOT.into(),
        name: name.into(),
        location: String::new(),
        managed: false,
        created_at: now_ms(),
    };
    store(&connection.id, login).ok_or("vaultFailed")?;
    Ok(connection)
}

fn login_from(body: &Value, now: i64) -> Option<Login> {
    Some(Login {
        access: body["access_token"].as_str()?.to_owned(),
        refresh: body["refresh_token"].as_str().map(str::to_owned),
        expires_at: body["expires_in"].as_i64().map(|seconds| now + seconds * 1000),
    })
}

fn store(id: &str, login: &Login) -> Option<()> {
    vault::save(id, &serde_json::to_string(login).ok()?).ok()
}

fn stored(id: &str) -> Option<Login> {
    serde_json::from_str(&vault::read(id)?).ok()
}

pub fn account(connection: &Connection) -> Account {
    Account {
        id: connection.id.clone(),
        tool: COPILOT,
        email: connection.name.clone(),
        plan: None,
        source: "GitHub",
        origin: Origin::Github,
        active: false,
        disabled: false,
        credential: stored(&connection.id).map(|login| Credential { token: login.access, workspace: None }),
        // Tokki memperbarui login ini sendiri, jadi masa berlakunya tidak menghentikan cek.
        expires_at: None,
        credential_mark: connection.created_at,
        cached_limits: Vec::new(),
    }
}

fn renew(agent: &Agent, id: &str, login: &Login) -> Result<Login, Outcome> {
    let Some(refresh) = &login.refresh else { return Err(Outcome::Rejected) };
    let form = [("client_id", CLIENT_ID), ("grant_type", "refresh_token"), ("refresh_token", refresh)];
    let body = post(agent, TOKEN_URL, &form).ok_or(Outcome::Unreachable)?;
    let renewed = login_from(&body, now_ms()).ok_or(Outcome::Rejected)?;
    // Token lama langsung mati setelah ditukar, jadi yang baru harus tersimpan sebelum dipakai.
    store(id, &renewed).ok_or(Outcome::Unreachable)?;
    Ok(renewed)
}

pub fn check(agent: &Agent, id: &str, now: i64) -> Outcome {
    quota(agent, id, now).unwrap_or_else(|outcome| outcome)
}

fn quota(agent: &Agent, id: &str, now: i64) -> Result<Outcome, Outcome> {
    let mut login = stored(id).ok_or(Outcome::Rejected)?;
    if login.expires_at.is_some_and(|time| time - now < RENEW_BEFORE_MS) {
        login = renew(agent, id, &login)?;
    }
    let body = get(agent, QUOTA_URL, &login.access)?;
    let limits = limits(&body, now).ok_or(Outcome::Unreadable)?;
    Ok(Outcome::Connected { limits, plan: body["copilot_plan"].as_str().map(str::to_owned) })
}

/// Hanya kredit premium yang dibatasi. Obrolan dan pelengkapan kode biasanya tanpa batas.
fn limits(body: &Value, now: i64) -> Option<Vec<Limit>> {
    let premium = &body["quota_snapshots"]["premium_interactions"];
    if premium["unlimited"].as_bool()? {
        return Some(Vec::new());
    }
    let reset =
        body["quota_reset_date_utc"].as_str().and_then(|text| DateTime::parse_from_rfc3339(text).ok());
    let period = reset.and_then(|end| Some((end - end.checked_sub_months(Months::new(1))?).num_minutes()));
    Some(vec![Limit {
        window: "premium".into(),
        minutes: period.unwrap_or(0),
        used: (100.0 - premium["percent_remaining"].as_f64()?).clamp(0.0, 100.0),
        resets_at: reset.map(|time| time.timestamp_millis()),
        observed_at: now,
        origin: "api".into(),
    }])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_monthly_premium_quota() {
        let body = serde_json::json!({
            "quota_reset_date_utc": "2027-01-01T00:00:00.000Z",
            "quota_snapshots": {"premium_interactions": {"unlimited": false, "percent_remaining": 37.5}}
        });
        let found = limits(&body, 1).unwrap();
        assert_eq!((found[0].used, found[0].minutes), (62.5, 31 * 24 * 60));
        assert_eq!(found[0].resets_at, Some(1_798_761_600_000));

        let unlimited = serde_json::json!({"quota_snapshots": {"premium_interactions": {"unlimited": true}}});
        assert!(limits(&unlimited, 1).unwrap().is_empty());
        assert!(limits(&serde_json::json!({"message": "Not Found"}), 1).is_none());
    }

    #[test]
    fn pending_answers_are_not_logins() {
        assert!(login_from(&serde_json::json!({"error": "authorization_pending"}), 0).is_none());
        let body = serde_json::json!({"access_token": "a", "refresh_token": "r", "expires_in": 28800});
        assert_eq!(login_from(&body, 1000).unwrap().expires_at, Some(28_801_000));
    }

    /// Memperbarui login asli yang tersimpan di brankas, tanpa mencetak isinya:
    /// `TOKKI_GITHUB=<nama pengguna> cargo test renews_a_real_login -- --ignored`
    #[test]
    #[ignore = "butuh akun GitHub yang sudah terhubung"]
    fn renews_a_real_login() {
        let id = format!("{COPILOT}:{}", std::env::var("TOKKI_GITHUB").unwrap());
        let agent = probe::agent();
        let before = stored(&id).expect("akun belum terhubung");
        assert!(before.refresh.is_some(), "GitHub tidak memberi refresh token");
        let Ok(after) = renew(&agent, &id, &before) else { panic!("pembaruan ditolak") };
        assert!(before.access != after.access);
        assert!(matches!(check(&agent, &id, now_ms()), Outcome::Connected { .. }));
    }
}
