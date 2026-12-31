//! Satu permintaan baca limit ke penyedia akun itu sendiri.

use std::time::Duration;

use serde_json::Value;
use ureq::Agent;
use ureq::http::Response;

use super::keys::{self, Provider, Verdict};
use super::policy::Outcome;
use super::{Account, claude, codex, github};
use crate::address;
use crate::sources::{CLAUDE, CODEX, COPILOT};

const CLAUDE_URL: &str = "https://api.anthropic.com/api/oauth/usage";
const CODEX_URL: &str = "https://chatgpt.com/backend-api/wham/usage";
pub const USER_AGENT: &str = concat!("Tokki/", env!("CARGO_PKG_VERSION"));

pub fn agent() -> Agent {
    let config = Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        .user_agent(USER_AGENT)
        .http_status_as_error(false)
        // Token tidak boleh ikut berpindah ke alamat lain.
        .max_redirects(0)
        .https_only(true)
        .build();
    address::agent(config)
}

pub fn run(agent: &Agent, account: &Account, now: i64) -> Outcome {
    let Some(credential) = &account.credential else { return Outcome::Rejected };
    if account.tool == COPILOT {
        return github::check(agent, &account.id, now);
    }
    if account.tool == keys::CUSTOM {
        return check_custom(credential.workspace.as_deref(), &credential.token);
    }
    if let Some(provider) = keys::provider(account.tool) {
        return check_key(agent, provider, &credential.token, now);
    }
    let bearer = format!("Bearer {}", credential.token);
    let request = match account.tool {
        CLAUDE => agent.get(CLAUDE_URL).header("anthropic-beta", "oauth-2025-04-20"),
        CODEX => {
            let request = agent.get(CODEX_URL);
            match &credential.workspace {
                Some(workspace) => request.header("ChatGPT-Account-Id", workspace),
                None => request,
            }
        }
        _ => return Outcome::Unreadable,
    };
    match request.header("Authorization", &bearer).call() {
        Ok(response) => interpret(response, account.tool, now),
        Err(_) => Outcome::Unreachable,
    }
}

/// Meminta daftar model, satu-satunya jawaban yang dimiliki semua layanan bergaya OpenAI.
fn check_custom(url: Option<&str>, key: &str) -> Outcome {
    // Diperiksa lagi, karena isi database bisa berubah di luar Tokki.
    let Some(url) = url.and_then(keys::clean_url) else { return Outcome::Unreadable };
    let config = Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        .user_agent(USER_AGENT)
        .http_status_as_error(false)
        .max_redirects(0)
        .build();
    let agent = address::agent(config);
    let request = agent.get(format!("{url}/models")).header("Authorization", format!("Bearer {key}"));
    match request.call().map(read) {
        Ok(Ok(_)) => Outcome::Connected { limits: Vec::new(), plan: None },
        Ok(Err(outcome)) => outcome,
        Err(_) => Outcome::Unreachable,
    }
}

fn check_key(agent: &Agent, provider: &Provider, key: &str, now: i64) -> Outcome {
    let request = agent
        .get(keys::address(provider, key))
        .header(provider.header, format!("{}{key}", provider.prefix))
        .header("anthropic-version", "2023-06-01");
    let Ok(response) = request.call() else { return Outcome::Unreachable };
    if provider.invalid_status == Some(response.status().as_u16()) {
        return Outcome::Rejected;
    }
    let body = match read(response) {
        Ok(body) => body,
        Err(outcome) => return outcome,
    };
    match keys::verdict(provider.tool, &body) {
        Verdict::Fine => Outcome::Connected {
            limits: keys::limits(provider.tool, &body, now),
            plan: keys::balance(provider.tool, &body),
        },
        Verdict::Refused => Outcome::Rejected,
        // Kunci Z.ai tanpa paket langganan tetap sah.
        Verdict::NoPlan if provider.tool == "zai-api" => {
            let request = agent.get(keys::ZAI_MODELS).header("Authorization", format!("Bearer {key}"));
            match request.call().map(read) {
                Ok(Ok(_)) => Outcome::Connected { limits: Vec::new(), plan: None },
                Ok(Err(outcome)) => outcome,
                Err(_) => Outcome::Unreachable,
            }
        }
        Verdict::NoPlan => Outcome::Unreadable,
    }
}

fn interpret(response: Response<ureq::Body>, tool: &str, now: i64) -> Outcome {
    let body = match read(response) {
        Ok(body) => body,
        Err(outcome) => return outcome,
    };
    let limits = if tool == CLAUDE { claude::limits(&body, now) } else { codex::limits(&body, now) };
    match limits {
        Some(limits) => Outcome::Connected { limits, plan: body["plan_type"].as_str().map(str::to_owned) },
        None => Outcome::Unreadable,
    }
}

pub fn read(mut response: Response<ureq::Body>) -> Result<Value, Outcome> {
    match response.status().as_u16() {
        200 => {}
        401 | 403 => return Err(Outcome::Rejected),
        429 => {
            let seconds = response
                .headers()
                .get("retry-after")
                .and_then(|value| value.to_str().ok()?.parse::<i64>().ok());
            return Err(Outcome::RateLimited { retry_after_ms: seconds.map(|value| value * 1000) });
        }
        _ => return Err(Outcome::Unreachable),
    }
    response.body_mut().read_json().map_err(|_| Outcome::Unreadable)
}
