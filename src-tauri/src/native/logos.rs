//! Logo setiap AI. Topengnya dibuat `scripts/export-logos.mjs` dari `src/assets/logos`.

use std::sync::OnceLock;

const SIDE: usize = 96;
const NAMES: &str = include_str!("assets/logos.txt");
static MASKS: OnceLock<Vec<u8>> = OnceLock::new();

/// Urutan logo untuk sebuah alat, penyedia, atau nama aplikasi. Yang tidak punya logo menghasilkan `None`.
pub fn find(name: &str) -> Option<usize> {
    let plain = name.trim_end_matches("-api").to_lowercase().replace(' ', "");
    let known = match plain.as_str() {
        "anthropic" | "claudecode" | "claudecoderouter" => "claude",
        "github" | "githubcopilotcli" => "copilot",
        "antigravitytools" => "antigravity",
        "codexswitcher" => "codex",
        "kimi-code" => "moonshot",
        other => other,
    };
    NAMES.lines().position(|line| line == known)
}

/// Kepekatan logo pada ukuran `side`, dirata-ratakan dari ukuran aslinya.
pub fn cover(index: usize, side: usize) -> Vec<u8> {
    let masks =
        MASKS.get_or_init(|| zstd::decode_all(&include_bytes!("assets/logos.zst")[..]).unwrap_or_default());
    let Some(mask) = masks.get(index * SIDE * SIDE..(index + 1) * SIDE * SIDE) else {
        return vec![0; side * side];
    };
    let span = |at: usize| (at * SIDE / side, ((at + 1) * SIDE).div_ceil(side).min(SIDE));
    let mut out = Vec::with_capacity(side * side);
    for row in 0..side {
        let (top, bottom) = span(row);
        for column in 0..side {
            let (left, right) = span(column);
            let sum: usize = (top..bottom)
                .flat_map(|y| &mask[y * SIDE + left..y * SIDE + right])
                .map(|part| usize::from(*part))
                .sum();
            out.push((sum / ((bottom - top) * (right - left))) as u8);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_names_have_a_logo_that_is_not_blank() {
        for name in ["claude", "anthropic-api", "Claude Code", "GitHub Copilot CLI", "zai-api", "LM Studio"] {
            let index = find(name).unwrap_or_else(|| panic!("{name} tanpa logo"));
            for side in [16, 24, 40] {
                let cover = cover(index, side);
                let filled = cover.iter().filter(|part| **part > 128).count();
                assert!(cover.len() == side * side && filled > side, "{name} kosong");
            }
        }
        assert_eq!((find("custom-api"), find("Zed")), (None, None));
    }
}
