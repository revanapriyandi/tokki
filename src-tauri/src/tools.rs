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
    tracked: bool,
}

const fn tool(
    name: &'static str,
    commands: &'static [&'static str],
    program: &'static str,
    data: &'static str,
    tracked: bool,
) -> Known {
    Known { name, commands, program, data, tracked }
}

const TOOLS: &[Known] = &[
    tool("Claude Code", &["claude"], "", ".claude/history.jsonl", true),
    tool("Codex", &["codex"], "", ".codex/auth.json", true),
    tool("OpenCode", &["opencode"], "OpenCode/OpenCode.exe", ".local/share/opencode/opencode.db", true),
    tool("GitHub Copilot CLI", &["copilot"], "", ".copilot/session-store.db", true),
    tool("Gemini CLI", &["gemini"], "", ".gemini/oauth_creds.json", true),
    tool("Qwen Code", &["qwen"], "", ".qwen/installation_id", true),
    tool("Cursor", &["cursor"], "cursor/Cursor.exe", "@config/Cursor/User/globalStorage/state.vscdb", false),
    tool(
        "Antigravity",
        &["antigravity"],
        "Antigravity/Antigravity.exe",
        "@config/Antigravity/User/globalStorage/state.vscdb",
        false,
    ),
    tool("Kiro", &["kiro"], "Kiro/Kiro.exe", "@config/Kiro/User/globalStorage/state.vscdb", false),
    tool(
        "Windsurf",
        &["windsurf"],
        "Windsurf/Windsurf.exe",
        "@config/Windsurf/User/globalStorage/state.vscdb",
        false,
    ),
    tool("Trae", &["trae"], "Trae/Trae.exe", "@config/Trae/User/globalStorage/state.vscdb", false),
    tool("Qoder", &["qoder"], "Qoder/Qoder.exe", ".qoder/settings.json", false),
    tool("Zed", &["zed"], "Zed/Zed.exe", "@config/Zed/settings.json", false),
    tool("Continue", &["cn"], "", ".continue/.onboarding_complete", false),
    tool("Grok", &["grok"], "", ".grok/auth.json", false),
    tool("Hermes", &["hermes"], "", ".hermes/config.yaml", true),
    tool("Kilo Code", &["kilo"], "", ".local/share/kilo/kilo.db", true),
    tool("Pi", &["pi"], "", ".pi/agent/settings.json", true),
    tool("Aider", &["aider"], "", ".aider/analytics.json", false),
    tool("Ollama", &["ollama"], "Ollama/ollama.exe", ".ollama/id_ed25519", false),
    tool("LM Studio", &["lms"], "LM Studio/LM Studio.exe", ".lmstudio/settings.json", false),
    tool("OmniRoute", &["omniroute"], "", ".omniroute/storage.sqlite", false),
    tool(
        "Claude Code Router",
        &["ccr"],
        "Claude Code Router/Claude Code Router.exe",
        "@config/claude-code-router/config.sqlite",
        false,
    ),
    tool("CC Switch", &[], "CC Switch/cc-switch.exe", ".cc-switch/cc-switch.db", false),
    tool("Codex Switcher", &[], "", ".codex-switcher/accounts.json", false),
    tool("Antigravity Tools", &[], "", ".antigravity_tools/accounts.json", false),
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
                tracked: tool.tracked,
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

pub fn servers() -> Vec<ServerView> {
    std::thread::scope(|scope| {
        let probes: Vec<_> = SERVERS
            .iter()
            .map(|(name, port)| {
                scope.spawn(move || ServerView { name, port: *port, online: is_listening(*port) })
            })
            .collect();
        probes.into_iter().filter_map(|probe| probe.join().ok()).collect()
    })
}

fn is_listening(port: u16) -> bool {
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    TcpStream::connect_timeout(&address, Duration::from_millis(250)).is_ok()
}
