//! Akun berupa kunci API. Semua alamat di sini terdokumentasi resmi dan tidak memakai kuota model.

use serde_json::Value;

use super::{Account, Credential, Origin, vault};
use crate::db::accounts::Limit;
use crate::db::connections::Connection;

pub struct Provider {
    pub tool: &'static str,
    pub url: &'static str,
    pub header: &'static str,
    pub prefix: &'static str,
    /// Status HTTP untuk kunci yang salah, di luar 401 dan 403.
    pub invalid_status: Option<u16>,
}

const fn bearer(tool: &'static str, url: &'static str, invalid_status: Option<u16>) -> Provider {
    Provider { tool, url, header: "Authorization", prefix: "Bearer ", invalid_status }
}

const PROVIDERS: &[Provider] = &[
    Provider {
        tool: "openai-api",
        url: "https://api.openai.com/v1/models",
        header: "Authorization",
        prefix: "Bearer ",
        invalid_status: None,
    },
    Provider {
        tool: "anthropic-api",
        url: "https://api.anthropic.com/v1/models",
        header: "x-api-key",
        prefix: "",
        invalid_status: None,
    },
    Provider {
        tool: "gemini-api",
        url: "https://generativelanguage.googleapis.com/v1beta/models",
        header: "x-goog-api-key",
        prefix: "",
        invalid_status: Some(400),
    },
    Provider {
        tool: "openrouter-api",
        url: "https://openrouter.ai/api/v1/key",
        header: "Authorization",
        prefix: "Bearer ",
        invalid_status: None,
    },
    Provider {
        tool: "deepseek-api",
        url: "https://api.deepseek.com/user/balance",
        header: "Authorization",
        prefix: "Bearer ",
        invalid_status: None,
    },
    bearer("xai-api", "https://api.x.ai/v1/models", Some(400)),
    bearer("mistral-api", "https://api.mistral.ai/v1/models", None),
    bearer("groq-api", "https://api.groq.com/openai/v1/models", None),
    bearer("moonshot-api", "https://api.moonshot.ai/v1/users/me/balance", None),
    bearer("zai-api", "https://api.z.ai/api/paas/v4/models", None),
    bearer("qwen-api", "https://dashscope-intl.aliyuncs.com/compatible-mode/v1/models", None),
    bearer("cohere-api", "https://api.cohere.com/v1/models", None),
    bearer("together-api", "https://api.together.xyz/v1/models", None),
    bearer("fireworks-api", "https://api.fireworks.ai/inference/v1/models", None),
    bearer("cerebras-api", "https://api.cerebras.ai/v1/models", None),
    bearer("huggingface-api", "https://huggingface.co/api/whoami-v2", None),
];

pub fn provider(tool: &str) -> Option<&'static Provider> {
    PROVIDERS.iter().find(|provider| provider.tool == tool)
}

pub fn account(connection: &Connection) -> Option<Account> {
    let provider = provider(&connection.tool)?;
    Some(Account {
        id: connection.id.clone(),
        tool: provider.tool,
        email: connection.name.clone(),
        plan: None,
        source: "",
        origin: Origin::Key,
        active: false,
        disabled: false,
        credential: vault::read(&connection.id).map(|token| Credential { token, workspace: None }),
        expires_at: None,
        credential_mark: connection.created_at,
        cached_limits: Vec::new(),
    })
}

/// Sisa saldo atau kredit bila penyedianya memberi tahu.
pub fn balance(tool: &str, body: &Value) -> Option<String> {
    match tool {
        "deepseek-api" => {
            let info = &body["balance_infos"][0];
            Some(format!("{} {}", info["total_balance"].as_str()?, info["currency"].as_str()?))
        }
        "moonshot-api" => Some(format!("{:.2} USD", body["data"]["available_balance"].as_f64()?)),
        "openrouter-api" => Some(format!("{:.2} USD", body["data"]["limit_remaining"].as_f64()?)),
        _ => None,
    }
}

/// Hanya OpenRouter yang punya batas belanja per kunci.
pub fn limits(tool: &str, body: &Value, now: i64) -> Vec<Limit> {
    let data = &body["data"];
    let (Some(limit), Some(left)) = (data["limit"].as_f64(), data["limit_remaining"].as_f64()) else {
        return Vec::new();
    };
    if tool != "openrouter-api" || limit <= 0.0 {
        return Vec::new();
    }
    vec![Limit {
        window: "credit".into(),
        minutes: 0,
        used: ((1.0 - left / limit) * 100.0).clamp(0.0, 100.0),
        resets_at: None,
        observed_at: now,
        origin: "api".into(),
    }]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_provider_is_unique_and_encrypted() {
        for (index, one) in PROVIDERS.iter().enumerate() {
            assert!(one.url.starts_with("https://") && one.tool.ends_with("-api"));
            assert!(PROVIDERS[index + 1..].iter().all(|other| other.tool != one.tool));
        }
    }

    #[test]
    fn reads_remaining_credit() {
        let body = serde_json::json!({"data": {"limit": 20.0, "limit_remaining": 5.0}});
        assert_eq!(limits("openrouter-api", &body, 1)[0].used, 75.0);
        assert_eq!(balance("openrouter-api", &body).as_deref(), Some("5.00 USD"));
        let unlimited = serde_json::json!({"data": {"limit": null, "limit_remaining": null}});
        assert!(limits("openrouter-api", &unlimited, 1).is_empty());
        let deepseek = serde_json::json!({"balance_infos": [{"currency": "CNY", "total_balance": "110.00"}]});
        assert_eq!(balance("deepseek-api", &deepseek).as_deref(), Some("110.00 CNY"));
    }
}
