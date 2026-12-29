<div align="center">

<img src="site/icon.svg" alt="" width="72" height="72">

# Tokki

**Ketahui sisa jatah AI Anda sebelum habis.**

Aplikasi desktop untuk memantau token, biaya, dan limit Claude Code, Codex, OpenCode, dan Copilot.<br>
Datanya dibaca dari log yang sudah ada di komputer Anda. Tanpa akun Tokki, tanpa server Tokki.

[![Rilis terbaru](https://img.shields.io/github/v/release/revanapriyandi/tokki?label=rilis)](https://github.com/revanapriyandi/tokki/releases/latest)
[![CI](https://github.com/revanapriyandi/tokki/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/revanapriyandi/tokki/actions/workflows/ci.yml)
[![Lisensi MIT](https://img.shields.io/github/license/revanapriyandi/tokki?label=lisensi)](LICENSE)

[**Unduh**](https://github.com/revanapriyandi/tokki/releases/latest) ·
[Fitur](#fitur) ·
[Privasi](#privasi) ·
[English](README.md)

</div>

![Token per hari selama 30 hari untuk Claude Code, Codex, dan OpenCode, beserta total dan jenis token](site/app.png)

<sub>Semua gambar memakai data contoh.</sub>

## Memasang

| Sistem | Berkas |
|---|---|
| Windows 10 dan 11 | `Tokki_<versi>_x64-setup.exe` |
| macOS 11 atau lebih baru, Intel dan Apple silicon | `Tokki_<versi>_universal.dmg` |
| Linux, x64 | `.AppImage`, `.deb`, atau `.rpm` |

Ambil berkasnya dari [rilis terbaru](https://github.com/revanapriyandi/tokki/releases/latest). Checksum ada di
`SHA256SUMS.txt`.

Installer belum ditandatangani, jadi sistem menampilkan peringatan saat pertama dibuka. Di Windows, pilih
**More info**, lalu **Run anyway**. Di macOS, buka **System Settings > Privacy & Security**, lalu pilih
**Open Anyway**.

Saat pertama dibuka, Tokki membaca log yang sudah ada dan menanyakan akun mana yang boleh dicek. Pemakaian tetap
terhitung walau Anda tidak menyetujui satu pun.

## Fitur

### Pemakaian dan biaya

Lihat token dan nilainya menurut harga API berdasarkan alat, model, proyek, sesi, hari, atau jam. Buka baris mana pun
untuk melihat porsi cache, token per permintaan, dan penghematannya. Tokki juga menunjukkan hari yang tidak biasa dan
jam tersibuk, membandingkan bulan ini dengan anggaran Anda, dan mengekspor tampilan apa pun ke CSV.

### Limit dan laju

![Limit dua akun yang sedang dipakai, salah satunya diperkirakan habis sebelum reset](site/limits.png)

Setiap limit menunjukkan berapa yang terpakai, kapan kembali penuh, dan apakah laju terakhir Anda cukup sampai saat
itu. Tokki memberi tahu sebelum limit habis dan saat jatahnya kembali penuh.

### Sekilas pandang

<img src="site/preview.png" alt="Pratinjau token hari ini, grafik per jam, alat, model, dan limit" width="300" align="right">

Pantau token hari ini dan jatah tertinggi tanpa membuka aplikasinya:

- **Windows:** di taskbar, di samping ikon sistem
- **macOS:** di menu bar
- **Linux:** di samping ikon panel

Klik angkanya untuk pratinjau per jam, alat, dan model. Di Linux, buka lewat **Lihat sekilas** di menu ikonnya.

Nyalakan di **Pengaturan > Aplikasi > Tampilkan pemakaian di taskbar**.

<br clear="right">

### Teman di desktop

![Lima maskot: kucing bos, kucing keren, kucing imut, kucing meme, dan kelinci](site/mascots.png)

Perkecil Tokki, lalu maskot 3D menggantikannya. Ia santai saat jatah longgar, cemas saat terlalu cepat terpakai, panik
menjelang batas, dan senang setelah reset. Pilih bentuknya, buat dari gambar sendiri, atau matikan.

### Nyaman dari papan ketik

| Tombol | Tindakan |
|---|---|
| `Ctrl+K` | Cari perintah dan proyek |
| `1` sampai `4` | Token, Biaya, Limit, Koneksi |
| `R` | Baca ulang log |
| `,` | Pengaturan |
| `?` | Semua pintasan |

Antarmukanya tersedia dalam bahasa Indonesia dan Inggris, dengan tema terang dan gelap.

## Privasi

- **Percakapan tidak pernah disimpan.** Database lokal hanya berisi angka, nama model, folder proyek, ID sesi, dan
  nama akun.
- **Log dan login hanya dibaca.** Tokki tidak pernah mengubah berkas milik alat lain.
- **Tidak ada akun yang dicek ke internet tanpa persetujuan Anda.** Setiap login hanya dikirim ke penyedianya sendiri.
- **Kunci API tersimpan di brankas sistem:** Windows Credential Manager, macOS Keychain, atau Secret Service.
- **Satu permintaan lain:** sekali sehari Tokki menanyakan versi terbaru ke GitHub. Ini bisa dimatikan.

Data Tokki ada di `%APPDATA%\Tokki`, `~/Library/Application Support/Tokki`, atau `~/.config/Tokki`.

## Alat yang didukung

| Alat | Pemakaian | Limit | Dibaca dari |
|---|:---:|:---:|---|
| Claude Code | ✓ | ✓ | `~/.claude/projects` |
| Codex | ✓ | ✓ | `~/.codex/sessions` |
| OpenCode | ✓ | | `~/.local/share/opencode/opencode.db` |
| Copilot CLI | ✓ | ✓ | `~/.copilot/session-store.db`, dan GitHub untuk limit |
| Antigravity Tools | | ✓ | `~/.antigravity_tools/accounts` |
| Kunci API OpenRouter | | ✓ | OpenRouter |

Kunci API OpenAI, Anthropic, Gemini, dan DeepSeek juga bisa dihubungkan untuk memastikan masih berlaku. DeepSeek
menampilkan sisa saldonya.

### Menambah akun

Tokki menemukan sendiri akun Claude Code, Codex, Codex Switcher, dan Antigravity Tools. Tambahkan yang lain lewat
**Koneksi > Hubungkan akun**:

- **GitHub**, untuk kredit premium Copilot. Anda menyetujui kode sekali pakai di github.com. Tokki tidak meminta scope
  apa pun, jadi tidak bisa membuka repositori Anda.
- **Login resmi.** Tokki menjalankan `codex login` atau `claude auth login` di folder terpisah, jadi akun utama tetap
  masuk.
- **Berkas login.** Pilih `auth.json` atau `.credentials.json` dari folder lain.
- **Kunci API.**

<details>
<summary><strong>Cara kerja cek akun</strong></summary>

<br>

- Satu akun per giliran: bawaannya tiap akun 60 menit, dengan jeda 60 detik antarakun.
- Akun yang tidak berubah dicek makin jarang, sampai delapan kali interval.
- Tidak ada permintaan otomatis bila log lokal sudah memuat limit yang baru.
- `429` mengikuti `Retry-After`. `401` atau `403` menghentikan cek sampai ada login baru.
- Tokki memperkenalkan diri sebagai `Tokki/<versi>`. Ia tidak pernah berpindah akun atau memperbarui login milik alat
  lain.
- Alamat limit Claude, Codex, dan Copilot tidak didokumentasikan secara resmi, jadi bisa berubah. Kunci API hanya
  memakai alamat yang terdokumentasi.

</details>

## Yang perlu diketahui

- Biaya adalah nilai menurut harga API, bukan tagihan langganan. Harganya diambil dari daftar LiteLLM pada
  28 Desember 2026, dan Anda bisa mengisi sendiri harga model yang belum dikenal.
- Log tidak mencatat pemilik akun, jadi pemakaian dihitung per alat, bukan per akun.
- Claude Code di macOS menyimpan login di Keychain, yang belum dibaca Tokki. Pemakaian tetap terhitung.
- Login Claude Code lewat Tokki berlaku beberapa jam, lalu perlu masuk ulang.
- Teks di taskbar hanya muncul di monitor utama, dan tidak di taskbar yang tegak.
- Di Linux, panelnya harus mendukung AppIndicator. GNOME memerlukan ekstensi untuk itu.
- Jeda cek saat internet berkuota hanya bekerja di Windows.
- Maskot memakai sekitar 220 MB memori selama tampil, dan tidak memakai apa pun bila dimatikan.

## Pengembangan

Dibuat dengan [Tauri 2](https://v2.tauri.app), Rust, React, dan SQLite. Anda memerlukan Node.js 22.18 atau lebih baru,
Rust stabil, dan [prasyarat Tauri](https://v2.tauri.app/start/prerequisites/) untuk sistem Anda.

```sh
npm install
npm run app      # mode pengembangan
npm run check    # format, lint, tipe, dan tes
npm run bundle   # installer di src-tauri/target/release/bundle
```

Laporan bug dan ide diterima di [Issues](https://github.com/revanapriyandi/tokki/issues). Baca
[CONTRIBUTING.md](CONTRIBUTING.md) sebelum mengerjakan perubahan besar, dan [SECURITY.md](SECURITY.md) untuk
melaporkan celah keamanan.

## Lisensi

[MIT](LICENSE). Namanya gabungan *tok* dari token dan *tokki*, kelinci dalam bahasa Korea.
