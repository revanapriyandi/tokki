# Tokki

[English](README.md)

Aplikasi desktop untuk melihat pemakaian token, nilai biaya, sisa limit, dan status koneksi semua akun AI
di komputer Anda. Dibuat dengan Tauri 2 (Rust), React, dan SQLite.

[Unduh untuk Windows, macOS, atau Linux](https://github.com/revanapriyandi/tokki/releases/latest)

![Tokki menampilkan token per hari, memakai data contoh](site/app.png)

## Yang dibaca

| Sumber | Lokasi | Dipakai untuk |
|---|---|---|
| Claude Code | `~/.claude/projects` | pemakaian |
| Codex | `~/.codex/sessions` (`.jsonl`, `.jsonl.zst`) | pemakaian dan limit |
| OpenCode | `~/.local/share/opencode/opencode.db` | pemakaian |
| Copilot CLI | `~/.copilot/session-store.db` | pemakaian |
| Login Claude, Codex, Codex Switcher | berkas login masing-masing alat | akun dan cek limit |
| Antigravity Tools | `~/.antigravity_tools/accounts` | akun dan limit tersimpan |

Semua sumber hanya dibaca. Data Tokki ada di `%APPDATA%\Tokki`, `~/Library/Application Support/Tokki`,
atau `~/.config/Tokki`. Databasenya hanya berisi angka, nama model, folder proyek, ID sesi, dan identitas
akun, tanpa isi percakapan dan token login.

## Yang bisa dilakukan

- Melihat token dan biaya menurut alat, model, proyek, sesi, hari, atau jam.
- Melihat setiap limit beserta laju terakhir dan perkiraan kapan habis.
- Menemukan jam tersibuk dan membandingkan bulan ini dengan anggaran.
- Mendapat pemberitahuan sebelum limit habis.
- Memakai semuanya dari papan ketik: `Ctrl+K` mencari perintah dan proyek.
- Mengekspor tampilan apa pun ke CSV.
- Membuka rincian setiap model, proyek, sesi, dan akun, atau menyaringnya dengan kata kunci.

## Di taskbar dan menu bar

Nyalakan **Tampilkan pemakaian di taskbar** di Pengaturan untuk melihat token hari ini dan jatah tertinggi tanpa
membuka Tokki. Di Windows angkanya ada di kiri ikon sistem, di macOS di menu bar, dan di Linux di samping ikon panel.
Klik angkanya untuk pratinjau: pemakaian per jam, per alat, per model, dan sisa limit. Di Linux pratinjau dibuka
lewat menu ikon, **Lihat sekilas**.

## Teman di desktop

![Lima maskot Tokki: kucing bos, kucing keren, kucing imut, kucing meme, dan kelinci](site/mascots.png)

Perkecil Tokki, lalu maskot 3D kecil muncul di atas jendela lain. Perasaannya mengikuti akun Anda: santai saat
jatah longgar, cemas saat terlalu cepat terpakai, panik menjelang batas, sedih saat habis, senang setelah reset,
dan marah saat login perlu diurus. Gelas kucing bos menunjukkan sisa jatah.

Klik untuk melihat info, elus, atau geser ke mana saja. Di Pengaturan Anda bisa memilih bentuk, warna, ukuran, dan
akun yang diikuti, mematikan jalan-jalannya, atau membuat stiker 3D dari gambar sendiri. Maskot memakai sekitar
220 MB selama tampil, dan tidak memakai apa pun bila dimatikan.

## Menghubungkan akun

Akun yang ditemukan otomatis baru dicek setelah Anda menyetujuinya. Akun lain bisa ditambahkan lewat:

- **GitHub**, untuk membaca kredit premium Copilot. Anda menyetujui Tokki dengan kode sekali pakai di github.com.
  Tokki tidak meminta scope apa pun, jadi tidak bisa membuka repositori Anda.
- **Login resmi:** Tokki menjalankan `codex login` atau `claude auth login` di folder terpisah, jadi akun
  utama tidak berubah.
- **Berkas login:** pilih `auth.json` atau `.credentials.json` dari folder lain.
- **Kunci API:** OpenAI, Anthropic, Gemini, OpenRouter, atau DeepSeek. Kuncinya disimpan di Windows
  Credential Manager, macOS Keychain, atau Secret Service.

## Cek akun

- Limit dibaca dari `api.anthropic.com` dan `chatgpt.com` memakai login akun itu sendiri. Kedua alamat ini
  tidak didokumentasikan secara resmi, jadi formatnya bisa berubah. Begitu pula kuota Copilot di `api.github.com`.
- Satu akun per giliran. Bawaannya tiap akun 60 menit, dengan jeda 60 detik antarakun.
- Akun yang tidak berubah dicek makin jarang, sampai delapan kali interval.
- Akun yang limitnya baru terbaca dari log lokal tidak dicek ke internet.
- `429` mengikuti `Retry-After`. `401` atau `403` menghentikan cek sampai ada login baru.
- Tokki memperkenalkan diri sebagai `Tokki/<versi>`, tidak memperbarui login milik alat lain, dan tidak berpindah akun.

## Keterbatasan

- Biaya adalah nilai setara harga API, bukan tagihan langganan.
- Claude Code di macOS menyimpan login di Keychain. Tokki belum membacanya, jadi hubungkan akunnya lewat
  kunci API. Pemakaian tetap terhitung.
- Login Claude Code lewat Tokki berlaku beberapa jam, lalu perlu masuk ulang.
- Teks di taskbar hanya muncul di monitor utama, dan tidak di taskbar yang tegak. Di Linux, panelnya harus mendukung
  AppIndicator. GNOME memerlukan ekstensi untuk itu.
- Penanda internet berkuota hanya tersedia di Windows.
- Sekali sehari Tokki menanyakan versi terbaru ke GitHub. Bisa dimatikan di Pengaturan.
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
