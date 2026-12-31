<div align="center">

<img src="site/icon.svg" alt="" width="72" height="72">

# Tokki

**Ketahui sisa jatah AI Anda sebelum habis.**

Aplikasi desktop untuk memantau token, biaya, dan limit Claude Code, Codex, Gemini CLI, dan enam alat lain.<br>
Datanya dibaca dari log yang sudah ada di komputer Anda. Tanpa akun Tokki, tanpa server Tokki.

[![Rilis terbaru](https://img.shields.io/github/v/release/revanapriyandi/tokki?label=rilis)](https://github.com/revanapriyandi/tokki/releases/latest)
[![CI](https://github.com/revanapriyandi/tokki/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/revanapriyandi/tokki/actions/workflows/ci.yml)
[![Lisensi MIT](https://img.shields.io/github/license/revanapriyandi/tokki?label=lisensi)](LICENSE)

[**Unduh**](https://github.com/revanapriyandi/tokki/releases/latest) ·
[Fitur](#fitur) ·
[Privasi](#privasi) ·
[English](README.md)

</div>

![Ringkasan 30 hari: token, nilai, dan porsi cache, porsi tiap alat, token per hari, dan hal yang menunggu Anda](site/app.png)

[Tonton perkenalannya, 23 detik](https://github.com/revanapriyandi/tokki/blob/main/site/intro.mp4)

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

### Ringkasan

Mulai dari angka yang penting: token, nilai harga API, porsi cache, dan permintaan, masing-masing dibandingkan dengan
periode sebelumnya. Arahkan kursor ke sebuah alat untuk memutar bola ke gugusnya dan meredupkan yang lain, atau klik
untuk membuka rinciannya. Di samping grafik ada daftar yang menunggu Anda: limit yang hampir habis, akun baru yang perlu
disetujui, atau anggaran yang akan terlewati.

Di bawahnya, setiap model yang Anda pakai tampil dengan token, biaya, permintaan, dan porsi cache-nya. Garis waktu menunjukkan kapan tiap sesi bekerja dalam 24 jam terakhir dan berapa yang berjalan bersamaan,
di samping sisa anggaran bulan ini. Kalender setahun menunjukkan hari tersibuk dan hari beruntun Anda. Laporan mingguan membandingkan tiap minggu dengan minggu sebelumnya, dan bisa
disimpan sebagai gambar. Kilas balik setahun merangkum semuanya di layar penuh, dibawakan kelima maskot. Geser bolanya untuk memutar, dan tunjuk sebuah titik untuk melihat proyeknya.

![Aktivitas setahun per hari, dan laporan mingguan beserta proyek dan model terbesarnya](site/activity.png)

### Pemakaian dan biaya

Lihat token dan nilainya menurut harga API berdasarkan alat, model, proyek, sesi, hari, atau jam. Buka baris mana pun
untuk melihat porsi cache, token per permintaan, dan penghematannya. Tokki juga menunjukkan hari yang tidak biasa dan
jam tersibuk, membandingkan bulan ini dengan anggaran Anda, dan mengekspor tampilan apa pun ke CSV.

Tab **Biaya** juga menghitung biaya token yang sama dengan harga model lain, dan bisa membatasi biaya tiap proyek. Setiap
halaman bisa disaring menurut alat, proyek, dan model. Klik sebuah sesi untuk mengikuti isi konteksnya dari awal sampai
akhir.

### Perkiraan yang belajar dari kebiasaan Anda

Model kecil yang dilatih di komputer Anda, dari pola jam dan hari Anda sendiri, memperkirakan pemakaian sampai akhir
hari dan akhir bulan. Dalam uji mundur pada pemakaian nyata, galatnya 33%, dibanding 41% untuk garis lurus.
Perkiraannya muncul setelah sekitar tiga minggu pemakaian, dan tidak ada data yang dikirim.

### Limit dan laju

![Limit dua akun yang sedang dipakai, salah satunya diperkirakan habis sebelum reset](site/limits.png)

Setiap limit menunjukkan berapa yang terpakai, kapan kembali penuh, dan apakah laju terakhir Anda cukup sampai saat
itu. Tokki memberi tahu sebelum limit habis dan saat jatahnya kembali penuh.

### Konteks dan memori

Cari kata di semua percakapan Claude Code, Codex, Gemini CLI, Qwen Code, Pi, OpenCode, dan Kilo Code, lalu buka sesinya.
Log hanya dibaca saat Anda mencari, dan isinya tidak disimpan.

Peta gelembung menunjukkan ke mana token Anda pergi: satu kelompok untuk tiap alat, satu gelembung untuk tiap proyek,
model, sesi, atau berkas memori, dan garis untuk pekerjaan yang sama di beberapa alat. Geser gelembungnya, atau klik untuk
membuka isinya. Tekan putar untuk melihat petanya tumbuh hari demi hari.

Lihat seberapa penuh konteks tiap sesi terbaru, sebelum alatnya meringkasnya. Tab yang sama memuat instruksi dan memori
yang dibaca alat AI Anda, seperti `CLAUDE.md`, `AGENTS.md`, dan folder memorinya. Buka sebuah baris untuk membacanya,
cari di dalam isinya, atau lihat berkas yang besar, kembar, atau lama tidak diubah. Tokki memberi tahu saat konteks sesi
yang sedang berjalan hampir penuh. Berkasnya hanya dibaca, dan hanya di komputer Anda.

### Sekilas pandang

<img src="site/preview.png" alt="Pratinjau token hari ini, grafik per jam, alat, dan model" width="300" align="right">

Pantau token hari ini dan alat yang sedang Anda pakai tanpa membuka aplikasinya. Tokki mengenalinya dari log
masing-masing, jadi beberapa alat bisa aktif sekaligus:

- **Windows:** di taskbar, di samping ikon sistem
- **macOS:** di menu bar
- **Linux:** di samping ikon panel

Klik angkanya untuk pemakaian hari ini per jam, alat, dan model, lalu klik baris mana pun untuk membukanya di aplikasi. Di Linux, buka lewat **Lihat sekilas** di menu ikonnya.

Awalnya mati. Nyalakan atau matikan dengan `T`, dari menu tray, atau di **Pengaturan > Taskbar** (**Umum** di macOS dan Linux).

<br clear="right">

### Beberapa akun

Pilih akun yang dipakai Codex atau Claude Code dengan satu klik. Tokki menyimpan dulu login yang sekarang, jadi Anda
bisa kembali kapan saja. Di Claude Code, yang diganti hanya akunnya; login konektor dan pengaturan Anda tetap utuh.

Tokki tidak pernah berpindah akun sendiri, apalagi untuk melewati limit.

### Harga yang selalu terbaru

Sekali sehari, atau setiap kali Anda menekan **Sinkronkan harga**, Tokki mencocokkan harga model dengan
[daftar publik LiteLLM](https://github.com/BerriAI/litellm). Harganya bertanggal, jadi pemakaian lama tetap memakai
harga lamanya. Tarif lebih tinggi untuk prompt panjang dihitung per permintaan.

Di **Pengaturan > Harga model** Anda bisa mengisi sendiri harga model apa pun. Tempel keempat angkanya sekaligus atau
salin dari model yang mirip, lalu Tokki melanjutkan ke model berikutnya yang belum punya harga.

### Teman di desktop

![Don mengetik di laptop dengan gelas di lantai, Kage bersedekap, Mochi bersorak, Oyen selonjoran, dan Kiko melompat](site/mascots.png)

Perkecil Tokki, lalu maskot 3D menggantikannya. Ia santai saat jatah longgar, cemas saat terlalu cepat terpakai, panik
menjelang batas, dan senang setelah reset. Pilih bentuknya, buat dari gambar sendiri, atau matikan.

Masing-masing punya nama, watak, dan gerak sendiri: Don yang angkuh, Kage yang pendiam, Mochi yang manja, Oyen yang
jahil, dan Kiko yang pemalu. Mereka mengetik saat alat AI Anda bekerja, jatuh dan mendarat saat dilepas, dan sesekali
menyapa Anda. Di Windows, maskot juga naik ke jendela aplikasi lain dan bisa disuruh merapikan ikon desktop, membuka
berkas di desktop, atau memperkecil semua jendela. Merapikan hanya mengubah letak ikon, dan bisa dikembalikan.

Maskot naik level dari hari aktif dan sesi Anda, bukan dari banyaknya token. Hadiahnya pita, topi pesta, topi wisuda,
mahkota, dan gerakan berputar.

Maskot juga mengingatkan Anda: istirahat setelah lama bekerja, jam tidur, baterai yang hampir habis, laptop yang tidak
pernah dimatikan, waktu salat, dan pengingat buatan Anda sendiri. Ia datang ke tengah layar membawa pesannya. Jadwal salat
dihitung di komputer Anda dengan kriteria Kementerian Agama. Saat laptop menganggur, ia membesar dan rebahan di tengah
layar, lalu pulang begitu Anda kembali. Istirahat, keadaan laptop, dan rebahan hanya ada di Windows.

Klik maskot untuk mengobrol lewat Claude Code atau Codex di komputer Anda. Bawaannya memakai yang terakhir Anda pakai, dan
hanya akun yang sudah Anda izinkan. Pesannya memakai jatah akun itu. Bisa diganti atau dimatikan di Pengaturan.

### Nyaman dari papan ketik

| Tombol | Tindakan |
|---|---|
| `Ctrl+K` | Cari perintah dan proyek |
| `1` sampai `6` | Ringkasan, Token, Biaya, Limit, Koneksi, Konteks |
| `[` dan `]` | Rentang lebih pendek atau lebih panjang |
| `R` | Baca ulang log |
| `C` | Cek semua akun |
| `N` | Hubungkan akun |
| `E` | Ekspor CSV |
| `M` | Tampilkan atau sembunyikan maskot |
| `T` | Tampilkan atau sembunyikan pemakaian di taskbar |
| `U` | Cek pembaruan (Windows) |
| `,` | Pengaturan |
| `?` | Semua pintasan |

Antarmukanya tersedia dalam bahasa Indonesia dan Inggris, dengan tema terang dan gelap.

## Privasi

- **Percakapan tidak pernah disimpan.** Database lokal hanya berisi angka, nama model, folder proyek, ID sesi, dan
  nama akun.
- **Log hanya dibaca.** Tokki mengubah login alat lain hanya bila Anda memilih akun lain untuknya.
- **Berkas memori tetap di tempatnya.** Tokki mendaftarnya dan menampilkan isinya saat Anda membukanya, tanpa menyimpan
  atau mengirimnya.
- **Tidak ada akun yang dicek ke internet tanpa persetujuan Anda.** Setiap login hanya dikirim ke penyedianya sendiri.
- **Maskot hanya membaca letak jendela lain,** bukan judul atau isinya. Nama ikon desktop dibaca saat Anda membuka daftar
  perintahnya, dan tidak dikirim ke mana pun.
- **Obrolan AI hanya berjalan saat Anda mengirim pesan.** Pesan Anda, jam, alat yang sedang bekerja, dan limit tertinggi
  dikirim ke penyedianya lewat CLI resmi. Percakapannya tidak disimpan. Sapaan baru dari AI, sekali sehari, mati sejak
  awal.
- **Cuaca untuk maskot mati sejak awal.** Bila dinyalakan, letak kota pilihan Anda dikirim ke open-meteo.com sekali sejam.
- **Kunci API tersimpan di brankas sistem:** Windows Credential Manager, macOS Keychain, atau Secret Service.
- **Dua permintaan lain:** Tokki menanyakan versi terbarunya ke GitHub tiap 4 jam, dan mengambil daftar harga sekali
  sehari. Keduanya bisa dimatikan.

Data Tokki ada di `%APPDATA%\Tokki`, `~/Library/Application Support/Tokki`, atau `~/.config/Tokki`.

## Alat yang didukung

| Alat | Pemakaian | Limit | Dibaca dari |
|---|:---:|:---:|---|
| Claude Code | ✓ | ✓ | `~/.claude/projects` |
| Codex | ✓ | ✓ | `~/.codex/sessions` |
| Copilot CLI | ✓ | ✓ | `~/.copilot/session-store.db`, dan GitHub untuk limit |
| Gemini CLI | ✓ | | `~/.gemini/tmp` |
| Qwen Code | ✓ | | `~/.qwen/projects` |
| OpenCode | ✓ | | `~/.local/share/opencode/opencode.db` |
| Kilo Code | ✓ | | `~/.local/share/kilo/kilo.db` |
| Hermes | ✓ | | `state.db` di folder Hermes |
| Pi | ✓ | | `~/.pi/agent/sessions` |
| Antigravity Tools | | ✓ | `~/.antigravity_tools/accounts` |

**Kunci API** OpenAI, Anthropic, Gemini, DeepSeek, OpenRouter, xAI, Mistral, Groq, Kimi, Kimi Code, Z.ai, MiniMax, Qwen,
Cohere, Together, Fireworks, Cerebras, dan Hugging Face bisa dihubungkan untuk memastikan masih berlaku. Begitu juga API
lain yang meniru OpenAI, serta server lokal seperti OmniRoute, 9router, LiteLLM, LM Studio, Ollama, dan Jan.

- **Limit:** paket Kimi Code, Z.ai, dan MiniMax, serta kunci OpenRouter yang punya batas belanja.
- **Saldo:** OpenRouter, DeepSeek, Kimi, dan kunci MiniMax yang membayar per pemakaian.

Limit langganan Gemini tidak dibaca, karena Google tidak mengizinkan aplikasi lain memakai login Gemini CLI.

### Menambah akun

Tokki menemukan sendiri akun Claude Code, Codex, Codex Switcher, dan Antigravity Tools. Tambahkan yang lain lewat
**Koneksi > Hubungkan akun**:

- **GitHub**, untuk kredit premium Copilot. Anda menyetujui kode sekali pakai di github.com. Tokki tidak meminta scope
  apa pun, jadi tidak bisa membuka repositori Anda.
- **Login di browser (OAuth)** untuk Codex dan Claude Code. Tokki menjalankan login resminya di folder terpisah, jadi
  akun utama tetap masuk.
- **Berkas login.** Pilih `auth.json` atau `.credentials.json` dari folder lain.
- **Kunci API.**

<details>
<summary><strong>Cara kerja cek akun</strong></summary>

<br>

- Satu akun per giliran: bawaannya tiap akun 60 menit, dengan jeda 60 detik antarakun.
- Akun yang tidak berubah dicek makin jarang, sampai delapan kali interval.
- Tidak ada permintaan otomatis bila log lokal sudah memuat limit yang baru.
- `429` mengikuti `Retry-After`. `401` atau `403` menghentikan cek sampai ada login baru.
- Tokki memperkenalkan diri sebagai `Tokki/<versi>` dan tidak pernah memperbarui login milik alat lain.
- Alamat limit Claude, Codex, dan Copilot tidak didokumentasikan secara resmi, jadi bisa berubah. Kunci API hanya
  memakai alamat yang terdokumentasi.

</details>

## Yang perlu diketahui

- Biaya adalah nilai menurut harga API, bukan tagihan langganan. Harga model yang belum dikenal bisa Anda isi sendiri.
- Tutup sesi yang masih terbuka sebelum pindah akun. Sesi itu bisa menulis ulang login lamanya.
- CC Switch dan Claude Code Router meneruskan permintaan yang sudah tercatat di log Claude Code dan Codex, jadi tidak
  dihitung lagi.
- Hermes hanya menyimpan jumlah per sesi, jadi tarif prompt panjangnya tidak bisa dihitung.
- Log tidak mencatat pemilik akun, jadi pemakaian dihitung per alat, bukan per akun.
- Claude Code di macOS menyimpan login di Keychain, yang belum dibaca Tokki. Pemakaian tetap terhitung.
- Login Claude Code lewat Tokki berlaku beberapa jam, lalu perlu masuk ulang.
- Teks di taskbar hanya muncul di monitor utama, dan tidak di taskbar yang tegak.
- Di Linux, panelnya harus mendukung AppIndicator. GNOME memerlukan ekstensi untuk itu.
- Jeda cek saat internet berkuota hanya bekerja di Windows.
- Di Windows, Tokki menggambar jendelanya sendiri tanpa WebView2: sekitar 4 MB memori di tray, 7 MB saat pratinjaunya
  terbuka, dan 20 MB saat jendela utamanya terbuka.
- Pembaruan otomatis mati sejak awal, dan hanya untuk Tokki yang dipasang lewat installer Windows. Installernya
  dicocokkan dengan checksum rilis di GitHub, tetapi belum ditandatangani.
- Di Windows, Tokki memakai sekitar 40 MB secara keseluruhan selama maskot tampil, karena digambar dengan Direct3D 11.
  Di macOS dan Linux, maskot berjalan di webview yang butuh lebih banyak. Bila dimatikan, tidak memakai apa pun.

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
