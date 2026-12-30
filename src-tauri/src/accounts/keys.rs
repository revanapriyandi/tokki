//! Akun berupa kunci API. Semua alamat di sini terdokumentasi resmi dan tidak memakai kuota model.

use serde_json::Value;

use super::{Account, Credential, Origin, vault};
use crate::db::accounts::Limit;
use crate::db::connections::Connection;
use crate::sources::parse_time;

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
    // Alamat yang sama dipakai plugin resmi `glm-plan-usage`, dan kuncinya dikirim tanpa `Bearer`.
    Provider {
        tool: "zai-api",
        url: "https://api.z.ai/api/monitor/usage/quota/limit",
        header: "Authorization",
        prefix: "",
        invalid_status: None,
    },
    bearer("kimi-code-api", "https://api.kimi.com/coding/v1/usages", None),
    bearer("minimax-api", "https://api.minimax.io/v1/token_plan/remains", None),
    bearer("qwen-api", "https://dashscope-intl.aliyuncs.com/compatible-mode/v1/models", None),
    bearer("cohere-api", "https://api.cohere.com/v1/models", None),
    bearer("together-api", "https://api.together.xyz/v1/models", None),
    bearer("fireworks-api", "https://api.fireworks.ai/inference/v1/models", None),
    bearer("cerebras-api", "https://api.cerebras.ai/v1/models", None),
    bearer("huggingface-api", "https://huggingface.co/api/whoami-v2", None),
];

/// Layanan mana pun yang meniru API OpenAI. Alamatnya diisi pengguna dan disimpan di `Connection::location`.
pub const CUSTOM: &str = "custom-api";

/// Kuncinya ada di brankas sistem, bukan di sebuah berkas login.
pub fn is_key(tool: &str) -> bool {
    tool == CUSTOM || provider(tool).is_some()
}

/// Alamat dasar yang aman dihubungi. HTTP biasa hanya untuk server di komputer ini, supaya kuncinya tidak
/// terkirim tanpa enkripsi.
pub fn clean_url(text: &str) -> Option<String> {
    let text = text.trim().trim_end_matches('/');
    let text = text.strip_suffix("/models").unwrap_or(text);
    let address = text.parse::<ureq::http::Uri>().ok()?;
    let host = address.host()?;
    let is_local = ["localhost", "127.0.0.1", "[::1]"].contains(&host);
    let is_safe = match address.scheme_str()? {
        "https" => true,
        "http" => is_local,
        _ => false,
    };
    // Nama dan sandi di dalam alamat tidak diterima, karena alamatnya tersimpan di luar brankas.
    let is_plain = address.query().is_none() && !address.authority()?.as_str().contains('@');
    (is_safe && is_plain).then(|| text.to_owned())
}

pub fn custom_account(connection: &Connection) -> Account {
    let url = Some(connection.location.clone());
    Account {
        id: connection.id.clone(),
        tool: CUSTOM,
        email: connection.name.clone(),
        plan: None,
        source: "",
        origin: Origin::Key,
        active: false,
        disabled: false,
        credential: vault::read(&connection.id).map(|token| Credential { token, workspace: url }),
        expires_at: None,
        credential_mark: connection.created_at,
        cached_limits: Vec::new(),
    }
}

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

/// Kunci yang membayar per pemakaian punya alamat lain daripada kunci paket.
pub fn address(provider: &Provider, key: &str) -> &'static str {
    match provider.tool {
        "minimax-api" if key.starts_with("sk-api") => "https://api.minimax.io/account/query_balance",
        _ => provider.url,
    }
}

/// Dipakai memastikan kuncinya masih berlaku bila akunnya tidak punya paket.
pub const ZAI_MODELS: &str = "https://api.z.ai/api/paas/v4/models";

#[derive(Debug, PartialEq)]
pub enum Verdict {
    Fine,
    Refused,
    /// Kuncinya dikenal, tetapi jawabannya tidak memuat paket.
    NoPlan,
}

/// Sebagian penyedia selalu menjawab status 200 dan menaruh kesalahannya di dalam isinya.
pub fn verdict(tool: &str, body: &Value) -> Verdict {
    let code = match tool {
        "zai-api" if body["success"] != true => body["code"].as_i64().unwrap_or(0),
        "minimax-api" => match body["base_resp"]["status_code"].as_i64() {
            Some(0) => return Verdict::Fine,
            code => code.unwrap_or(0),
        },
        _ => return Verdict::Fine,
    };
    if [401, 403, 1000, 1001, 1002, 1003, 1004, 2049].contains(&code) {
        Verdict::Refused
    } else {
        Verdict::NoPlan
    }
}

/// Sisa saldo atau kredit bila penyedianya memberi tahu.
pub fn balance(tool: &str, body: &Value) -> Option<String> {
    match tool {
        "deepseek-api" => {
            let info = &body["balance_infos"][0];
            Some(format!("{} {}", info["total_balance"].as_str()?, info["currency"].as_str()?))
        }
        "moonshot-api" => Some(format!("{:.2} USD", body["data"]["available_balance"].as_f64()?)),
        "zai-api" => body["data"]["level"].as_str().map(str::to_owned),
        "minimax-api" => Some(format!("{} USD", body["available_amount"].as_str()?)),
        "openrouter-api" => Some(format!("{:.2} USD", body["data"]["limit_remaining"].as_f64()?)),
        _ => None,
    }
}

pub fn limits(tool: &str, body: &Value, now: i64) -> Vec<Limit> {
    match tool {
        "zai-api" => zai(body, now),
        "kimi-code-api" => kimi(body, now),
        "minimax-api" => minimax(body, now),
        "openrouter-api" => openrouter(body, now),
        _ => Vec::new(),
    }
}

/// Satu jatah berjangka. Nama jendelanya disamakan dengan Claude dan Codex supaya tampil dengan bahasa yang sama.
fn window(minutes: i64, used: f64, resets_at: Option<i64>, now: i64) -> Limit {
    let window = match minutes {
        300 => "five_hour".into(),
        10_080 => "seven_day".into(),
        other => format!("minutes_{other}"),
    };
    let used = used.clamp(0.0, 100.0);
    Limit { window, minutes, used, resets_at, observed_at: now, origin: "api".into() }
}

/// Angka yang kadang dikirim sebagai teks.
fn number(value: &Value) -> Option<f64> {
    value.as_f64().or_else(|| value.as_str()?.parse().ok()).filter(|number| number.is_finite())
}

fn zai(body: &Value, now: i64) -> Vec<Limit> {
    let read = |one: &Value| {
        let used = number(&one["percentage"])?;
        let resets_at = one["nextResetTime"].as_i64().filter(|time| *time > 0);
        let count = one["number"].as_i64().filter(|count| (1..=1000).contains(count))?;
        let minutes = match (one["type"].as_str()?, one["unit"].as_i64()?) {
            ("TOKENS_LIMIT", 3) => count * 60,
            ("TOKENS_LIMIT", 6) => count * 10_080,
            // Jatah alat MCP per bulan, terpisah dari jatah model.
            ("TIME_LIMIT", _) => {
                return Some(Limit { window: "mcp".into(), ..window(43_200, used, resets_at, now) });
            }
            _ => return None,
        };
        Some(window(minutes, used, resets_at, now))
    };
    body["data"]["limits"].as_array().into_iter().flatten().filter_map(read).collect()
}

fn kimi(body: &Value, now: i64) -> Vec<Limit> {
    let read = |data: &Value, minutes: i64| {
        let most = number(&data["limit"]).filter(|most| *most > 0.0)?;
        let used = number(&data["used"]).or_else(|| Some(most - number(&data["remaining"])?))?;
        let reset = ["resetTime", "reset_time", "resetAt", "reset_at"];
        let resets_at = reset.iter().find_map(|key| parse_time(data[*key].as_str()?));
        Some(window(minutes, used / most * 100.0, resets_at, now))
    };
    let short = body["limits"].as_array().into_iter().flatten().filter_map(|one| {
        let span = &one["window"];
        let unit = span["timeUnit"].as_str()?;
        let length = match unit {
            _ if unit.contains("MINUTE") => 1,
            _ if unit.contains("HOUR") => 60,
            _ if unit.contains("DAY") => 1440,
            _ => return None,
        };
        let count = number(&span["duration"]).filter(|count| (1.0..=100_000.0).contains(count))?;
        read(&one["detail"], count as i64 * length)
    });
    short.chain(read(&body["usage"], 10_080)).collect()
}

/// Paketnya membagi jatah per jenis model. Yang ditampilkan hanya jatah umum, yang dipakai untuk menulis kode.
fn minimax(body: &Value, now: i64) -> Vec<Limit> {
    let models = body["model_remains"].as_array().map_or(&[][..], Vec::as_slice);
    let Some(one) = models.iter().find(|one| one["model_name"] == "general").or(models.first()) else {
        return Vec::new();
    };
    let read = |part: &str, from: &str, to: &str| {
        // Status 3 berarti tanpa batas, atau tidak termasuk paketnya.
        if one[format!("current_{part}_status")] == 3 {
            return None;
        }
        let left = number(&one[format!("current_{part}_remaining_percent")])?;
        let (start, end) = (one[from].as_i64()?, one[to].as_i64()?);
        let minutes = ((end - start) as f64 / 60_000.0).round() as i64;
        (minutes > 0).then(|| window(minutes, 100.0 - left, Some(end), now))
    };
    let short = read("interval", "start_time", "end_time");
    let weekly = read("weekly", "weekly_start_time", "weekly_end_time");
    short.into_iter().chain(weekly).collect()
}

/// Batas belanja per kunci.
fn openrouter(body: &Value, now: i64) -> Vec<Limit> {
    let data = &body["data"];
    let (Some(limit), Some(left)) = (data["limit"].as_f64(), data["limit_remaining"].as_f64()) else {
        return Vec::new();
    };
    if limit <= 0.0 {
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
    fn plan_limits_are_read_from_each_provider() {
        let read = |tool, body: Value| -> Vec<(String, i64, i64, Option<i64>)> {
            let all = limits(tool, &body, 1).into_iter();
            all.map(|one| (one.window, one.minutes, one.used.round() as i64, one.resets_at)).collect()
        };
        let zai = serde_json::json!({"code": 200, "success": true, "data": {"level": "pro", "limits": [
            {"type": "TOKENS_LIMIT", "unit": 3, "number": 5, "percentage": 12},
            {"type": "TOKENS_LIMIT", "unit": 6, "number": 1, "percentage": 40, "nextResetTime": 1_779_792_169_974_i64},
            {"type": "TIME_LIMIT", "unit": 5, "number": 1, "usage": 1000, "percentage": 3},
            {"type": "BARU", "unit": 9, "number": 1, "percentage": 99},
        ]}});
        assert_eq!(verdict("zai-api", &zai), Verdict::Fine);
        assert_eq!(balance("zai-api", &zai).as_deref(), Some("pro"));
        assert_eq!(
            read("zai-api", zai),
            [
                ("five_hour".into(), 300, 12, None),
                ("seven_day".into(), 10_080, 40, Some(1_779_792_169_974)),
                ("mcp".into(), 43_200, 3, None),
            ]
        );
        let kimi = serde_json::json!({
            "usage": {"limit": "2048", "used": "512", "resetTime": "2026-01-01T00:00:00.123456789Z"},
            "limits": [{"window": {"duration": 300, "timeUnit": "TIME_UNIT_MINUTE"},
                        "detail": {"limit": "200", "remaining": "150"}}],
        });
        let new_year = parse_time("2026-01-01T00:00:00.123Z");
        assert_eq!(
            read("kimi-code-api", kimi),
            [("five_hour".into(), 300, 25, None), ("seven_day".into(), 10_080, 25, new_year)]
        );
        let hour = 3_600_000_i64;
        let minimax = serde_json::json!({"base_resp": {"status_code": 0}, "model_remains": [
            {"model_name": "video", "current_interval_status": 3, "current_weekly_status": 3},
            {"model_name": "general", "start_time": 0, "end_time": 5 * hour, "current_interval_status": 1,
             "current_interval_remaining_percent": 70, "current_weekly_status": 3,
             "current_weekly_remaining_percent": 100, "weekly_start_time": 0, "weekly_end_time": 168 * hour},
        ]});
        assert_eq!(read("minimax-api", minimax), [("five_hour".into(), 300, 30, Some(5 * hour))]);
    }

    #[test]
    fn errors_inside_a_successful_answer_are_noticed() {
        // Jawaban asli untuk kunci palsu, 2026-12-30.
        let zai = serde_json::json!({"code": 401, "msg": "token expired or incorrect", "success": false});
        let minimax = serde_json::json!({"base_resp": {"status_code": 1004, "status_msg": "login fail"}});
        assert_eq!(verdict("zai-api", &zai), Verdict::Refused);
        assert_eq!(verdict("minimax-api", &minimax), Verdict::Refused);
        assert_eq!(verdict("zai-api", &serde_json::json!({"code": 500, "success": false})), Verdict::NoPlan);
        assert_eq!(verdict("deepseek-api", &serde_json::json!({})), Verdict::Fine);
    }

    #[test]
    fn a_custom_address_is_encrypted_unless_it_is_this_computer() {
        let clean = |text| clean_url(text);
        assert_eq!(clean(" https://contoh.id/v1/ ").as_deref(), Some("https://contoh.id/v1"));
        assert_eq!(clean("https://contoh.id/v1/models").as_deref(), Some("https://contoh.id/v1"));
        assert_eq!(clean("http://localhost:1234/v1").as_deref(), Some("http://localhost:1234/v1"));
        for refused in [
            "http://contoh.id/v1",
            "http://localhost.contoh.id/v1",
            "https://nama:sandi@contoh.id/v1",
            "https://contoh.id/v1?key=a",
            "file:///C:/rahasia",
            "contoh.id",
            "",
        ] {
            assert_eq!(clean(refused), None, "{refused}");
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
