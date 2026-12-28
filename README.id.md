# Meteran

[English](README.md)

Aplikasi desktop untuk melihat pemakaian token, nilai biaya, sisa limit, dan status koneksi semua akun AI
di komputer Anda. Dibuat dengan Tauri 2 (Rust), React, dan SQLite.

[Unduh untuk Windows, macOS, atau Linux](https://github.com/revanapriyandi/meteran/releases/latest)

![Meteran menampilkan token per hari, memakai data contoh](site/app.png)

## Yang dibaca

| Sumber | Lokasi | Dipakai untuk |
|---|---|---|
| Claude Code | `~/.claude/projects` | pemakaian |
| Codex | `~/.codex/sessions` (`.jsonl`, `.jsonl.zst`) | pemakaian dan limit |
| OpenCode | `~/.local/share/opencode/opencode.db` | pemakaian |
| Copilot CLI | `~/.copilot/session-store.db` | pemakaian |
| Login Claude, Codex, Codex Switcher | berkas login masing-masing alat | akun dan cek limit |
| Antigravity Tools | `~/.antigravity_tools/accounts` | akun dan limit tersimpan |

Semua sumber hanya dibaca. Data Meteran ada di `%APPDATA%\Meteran`, `~/Library/Application Support/Meteran`,
atau `~/.config/Meteran`. Databasenya hanya berisi angka, nama model, folder proyek, ID sesi, dan identitas
akun, tanpa isi percakapan dan token login.

## Menghubungkan akun

Akun yang ditemukan otomatis baru dicek setelah Anda menyetujuinya. Akun lain bisa ditambahkan lewat:

- **Login resmi:** Meteran menjalankan `codex login` atau `claude auth login` di folder terpisah, jadi akun
  utama tidak berubah.
- **Berkas login:** pilih `auth.json` atau `.credentials.json` dari folder lain.
- **Kunci API:** OpenAI, Anthropic, Gemini, OpenRouter, atau DeepSeek. Kuncinya disimpan di Windows
  Credential Manager, macOS Keychain, atau Secret Service.

## Cek akun

- Limit dibaca dari `api.anthropic.com` dan `chatgpt.com` memakai login akun itu sendiri. Kedua alamat ini
  tidak didokumentasikan secara resmi, jadi formatnya bisa berubah.
- Satu akun per giliran. Bawaannya tiap akun 60 menit, dengan jeda 60 detik antarakun.
- Akun yang tidak berubah dicek makin jarang, sampai delapan kali interval.
- Akun yang limitnya baru terbaca dari log lokal tidak dicek ke internet.
- `429` mengikuti `Retry-After`. `401` atau `403` menghentikan cek sampai ada login baru.
- Meteran memperkenalkan diri sebagai `Meteran/<versi>`, tidak memperbarui login, dan tidak berpindah akun.

## Keterbatasan

- Biaya adalah nilai setara harga API, bukan tagihan langganan.
- Claude Code di macOS menyimpan login di Keychain. Meteran belum membacanya, jadi hubungkan akunnya lewat
  kunci API. Pemakaian tetap terhitung.
- Login Claude Code lewat Meteran berlaku beberapa jam, lalu perlu masuk ulang.
- Penanda internet berkuota hanya tersedia di Windows.
- Installer belum ditandatangani. Windows dan macOS akan menampilkan peringatan saat pertama dibuka.
- Log tidak mencatat pemilik akun. Pemakaian dihitung per alat, bukan per akun.
- Harga di `src-tauri/src/usage/prices.json` diambil dari daftar LiteLLM pada 28 Desember 2026.

## Pengembangan

```powershell
npm install
npm run app      # mode pengembangan
npm run bundle   # installer di src-tauri/target/release/bundle/nsis
npm test
cargo test --manifest-path src-tauri/Cargo.toml
```

Skrip di `scripts/` menguji aplikasi asli di Windows: `connect.mjs` (persetujuan dan koneksi akun),
`interact.mjs` (alur klik), dan `drive.mjs` (tangkapan layar, papan ketik, axe WCAG 2.2 AA).

## Lisensi

[MIT](LICENSE)
