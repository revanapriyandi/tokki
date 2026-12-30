//! Alat AI yang terpasang dan server AI lokal yang sedang berjalan.

use std::env;
use std::fs;
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use serde::Serialize;

use crate::paths::{config_dir, home};

struct Known {
    name: &'static str,
    /// Nama perintah di PATH.
    commands: &'static [&'static str],
    /// Program dengan jendela, relatif terhadap `%LOCALAPPDATA%\Programs`. Di macOS dicari di `/Applications`.
    program: &'static str,
    /// Berkas yang hanya dibuat oleh alat ini, relatif terhadap folder rumah. `@config` adalah folder data aplikasi.
    data: &'static str,
    /// Nama sumber log yang dihitung Tokki. Kosong bila lognya tidak memuat token.
    source: &'static str,
}

const fn tool(
    name: &'static str,
    commands: &'static [&'static str],
    program: &'static str,
    data: &'static str,
    source: &'static str,
) -> Known {
    Known { name, commands, program, data, source }
}

const TOOLS: &[Known] = &[
    tool("Claude Code", &["claude"], "", ".claude/history.jsonl", "claude"),
    tool("Codex", &["codex"], "", ".codex/auth.json", "codex"),
    tool("OpenCode", &["opencode"], "OpenCode/OpenCode.exe", ".local/share/opencode/opencode.db", "opencode"),
    tool("GitHub Copilot CLI", &["copilot"], "", ".copilot/session-store.db", "copilot"),
    tool("Gemini CLI", &["gemini"], "", ".gemini/oauth_creds.json", "gemini"),
    tool("Qwen Code", &["qwen"], "", ".qwen/installation_id", "qwen"),
    tool("Cursor", &["cursor"], "cursor/Cursor.exe", "@config/Cursor/User/globalStorage/state.vscdb", ""),
    tool(
        "Antigravity",
        &["antigravity"],
        "Antigravity/Antigravity.exe",
        "@config/Antigravity/User/globalStorage/state.vscdb",
        "",
    ),
    tool("Kiro", &["kiro"], "Kiro/Kiro.exe", "@config/Kiro/User/globalStorage/state.vscdb", ""),
    tool(
        "Windsurf",
        &["windsurf"],
        "Windsurf/Windsurf.exe",
        "@config/Windsurf/User/globalStorage/state.vscdb",
        "",
    ),
    tool("Trae", &["trae"], "Trae/Trae.exe", "@config/Trae/User/globalStorage/state.vscdb", ""),
    tool("Qoder", &["qoder"], "Qoder/Qoder.exe", ".qoder/settings.json", ""),
    tool("Zed", &["zed"], "Zed/Zed.exe", "@config/Zed/settings.json", ""),
    tool("Continue", &["cn"], "", ".continue/.onboarding_complete", ""),
    tool("Grok", &["grok"], "", ".grok/auth.json", ""),
    tool("Hermes", &["hermes"], "", ".hermes/config.yaml", "hermes"),
    tool("Kilo Code", &["kilo"], "", ".local/share/kilo/kilo.db", "kilo"),
    tool("Pi", &["pi"], "", ".pi/agent/settings.json", "pi"),
    tool("Aider", &["aider"], "", ".aider/analytics.json", ""),
    tool("Ollama", &["ollama"], "Ollama/ollama.exe", ".ollama/id_ed25519", ""),
    tool("LM Studio", &["lms"], "LM Studio/LM Studio.exe", ".lmstudio/settings.json", ""),
    tool("OmniRoute", &["omniroute"], "", ".omniroute/storage.sqlite", ""),
    tool(
        "Claude Code Router",
        &["ccr"],
        "Claude Code Router/Claude Code Router.exe",
        "@config/claude-code-router/config.sqlite",
        "",
    ),
    tool("CC Switch", &[], "CC Switch/cc-switch.exe", ".cc-switch/cc-switch.db", ""),
    tool("Codex Switcher", &[], "", ".codex-switcher/accounts.json", ""),
    tool("Antigravity Tools", &[], "", ".antigravity_tools/accounts.json", ""),
];

const SERVERS: &[(&str, u16)] = &[
    ("Ollama", 11434),
    ("LM Studio", 1234),
    ("OmniRoute / 9router", 20128),
    ("Claude Code Router", 3456),
    ("Antigravity Tools", 8045),
    ("CC Switch", 15721),
    ("Jan", 1337),
];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolView {
    pub name: &'static str,
    /// Salah berarti hanya data lamanya yang tersisa.
    pub installed: bool,
    pub location: String,
    pub last_used: Option<i64>,
    pub tracked: bool,
    /// Dipakai di `disabled_sources` saat pengguna memutuskan alat ini.
    pub key: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerView {
    pub name: &'static str,
    pub port: u16,
    pub online: bool,
}

pub fn installed() -> Vec<ToolView> {
    let folders = search_folders();
    let mut found: Vec<ToolView> = TOOLS
        .iter()
        .filter_map(|tool| {
            let data = match tool.data.strip_prefix("@config/") {
                Some(rest) => config_dir().join(rest),
                None => home().join(tool.data),
            };
            let program = program(tool.program);
            let executable = command(&folders, tool.commands).or(program);
            let last_used = modified(&data);
            let installed = executable.is_some();
            let location = executable.or_else(|| last_used.map(|_| data))?;
            Some(ToolView {
                name: tool.name,
                installed,
                location: location.components().collect::<PathBuf>().to_string_lossy().into_owned(),
                last_used,
                tracked: !tool.source.is_empty(),
                key: if tool.source.is_empty() { tool.name } else { tool.source },
            })
        })
        .collect();
    found.sort_by_key(|tool| (!tool.installed, std::cmp::Reverse(tool.last_used)));
    found
}

fn program(name: &str) -> Option<PathBuf> {
    if name.is_empty() {
        return None;
    }
    let path = if cfg!(target_os = "macos") {
        Path::new("/Applications").join(Path::new(name).with_extension("app").file_name()?)
    } else {
        PathBuf::from(env::var_os("LOCALAPPDATA")?).join("Programs").join(name)
    };
    path.exists().then_some(path)
}

fn search_folders() -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> =
        env::var_os("PATH").map(|path| env::split_paths(&path).collect()).unwrap_or_default();
    // Folder relatif akan menunjuk ke tempat aplikasi dijalankan, yang isinya belum tentu dipercaya.
    folders.retain(|folder| folder.is_absolute());
    folders.push(home().join(".local/bin"));
    folders.push(config_dir().join("npm"));
    folders
}

pub fn find_command(name: &str) -> Option<PathBuf> {
    command(&search_folders(), &[name])
}

fn command(folders: &[PathBuf], names: &[&str]) -> Option<PathBuf> {
    folders.iter().find_map(|folder| {
        names.iter().find_map(|name| {
            let endings: &[&str] = if cfg!(windows) { &[".exe", ".cmd", ".bat"] } else { &[""] };
            endings.iter().map(|ending| folder.join(format!("{name}{ending}"))).find(|path| path.is_file())
        })
    })
}

fn modified(path: &Path) -> Option<i64> {
    let time = fs::metadata(path).ok()?.modified().ok()?;
    Some(time.duration_since(UNIX_EPOCH).ok()?.as_millis() as i64)
}

/// Nama sebuah server di `disabled_sources`.
pub fn server_key(port: u16) -> String {
    format!("port:{port}")
}

/// Server yang diputuskan tidak pernah dihubungi.
pub fn servers(disabled: &[String]) -> Vec<ServerView> {
    std::thread::scope(|scope| {
        let probes: Vec<_> = SERVERS
            .iter()
            .map(|(name, port)| {
                let is_off = disabled.contains(&server_key(*port));
                scope.spawn(move || ServerView { name, port: *port, online: !is_off && is_listening(*port) })
            })
            .collect();
        probes.into_iter().filter_map(|probe| probe.join().ok()).collect()
    })
}

fn is_listening(port: u16) -> bool {
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    TcpStream::connect_timeout(&address, Duration::from_millis(250)).is_ok()
}
