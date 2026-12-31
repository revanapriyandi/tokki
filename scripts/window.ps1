# Uji jendela utama native lewat UI Automation, jalur yang sama dengan pembaca layar.
# Jalankan aplikasinya seperti di CONTRIBUTING.md, dengan TOKKI_TEST_WINDOW=1 dan bahasa Indonesia.
# -App memilih prosesnya, supaya Tokki yang terpasang tidak ikut diklik.
param([string]$App = 'tokki')
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class Native {
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowW(string c, string t);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowExW(IntPtr p, IntPtr a, string c, string t);
  [DllImport("user32.dll")] public static extern int GetWindowThreadProcessId(IntPtr h, out int p);
  [DllImport("user32.dll")] public static extern bool IsZoomed(IntPtr h);
  [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
  [DllImport("user32.dll")] public static extern bool IsWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
}
'@
$none = [NullString]::Value
function Own($parent, $class) {
  $one = [IntPtr]::Zero
  while (($one = [Native]::FindWindowExW($parent, $one, $class, $none)) -ne 0) {
    $owner = 0
    [void][Native]::GetWindowThreadProcessId($one, [ref]$owner)
    if ((Get-Process -Id $owner).ProcessName -eq $App) { return $one }
  }
  [IntPtr]::Zero
}
$handle = Own ([IntPtr]::Zero) 'TokkiMain'
if ($handle -eq 0) { throw 'jendela tidak ditemukan' }
$window = [Windows.Automation.AutomationElement]::FromHandle($handle)
$everything = [Windows.Automation.Condition]::TrueCondition

function All { $window.FindAll('Descendants', $everything) }
function Find($name) {
  foreach ($try in 1..40) {
    foreach ($one in All) { if ($one.Current.Name -eq $name) { return $one } }
    Start-Sleep -Milliseconds 100
  }
  throw "tidak ada: $name"
}
function Has($text) {
  foreach ($try in 1..40) {
    foreach ($one in All) { if ($one.Current.Name -like "*$text*") { return $true } }
    Start-Sleep -Milliseconds 100
  }
  $false
}
function Press($name) {
  $one = Find $name
  # Tombol yang pekerjaannya sedang berjalan baru bisa ditekan setelah selesai.
  foreach ($try in 1..100) { if ($one.Current.IsEnabled) { break }; Start-Sleep -Milliseconds 100; $one = Find $name }
  $pattern = $null
  if ($one.TryGetCurrentPattern([Windows.Automation.InvokePattern]::Pattern, [ref]$pattern)) { $pattern.Invoke() }
  elseif ($one.TryGetCurrentPattern([Windows.Automation.TogglePattern]::Pattern, [ref]$pattern)) { $pattern.Toggle() }
  elseif ($one.TryGetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern, [ref]$pattern)) { $pattern.Select() }
  else { throw "$name tidak bisa diklik" }
  Start-Sleep -Milliseconds 500
}
function IsOn($name) {
  (Find $name).GetCurrentPattern([Windows.Automation.TogglePattern]::Pattern).Current.ToggleState -eq 'On'
}
function Step($name, $test) { & $test; "lulus: $name" }
function Check($value, $text) { if (-not $value) { throw "gagal: $text" } }

Step 'data asli tampil dan setiap tab terbuka' {
  Press 'Ringkasan'; Check (Has 'Token menurut alat') 'ringkasan'
  Check (Has 'Sesi 24 jam terakhir') 'garis waktu sesi'
  Check (Has 'Anggaran bulan ini') 'kartu anggaran'
  Press 'Token'; Check (Has 'token diproses') 'angka token'
  Press 'Biaya'; Check (Has 'nilai setara harga API') 'biaya'; Check (Has 'Bandingkan model') 'pembanding model'
  Press 'Limit'; Check (Has 'akun') 'limit'
  Press 'Koneksi'; Check (Has 'Alat AI di komputer ini') 'alat'
  Press 'Konteks'; Check (Has 'Memori dan instruksi') 'konteks dan memori'
  Press 'Token'
}
function MascotIs($shown) {
  foreach ($try in 1..80) {
    if ([Native]::IsWindowVisible((Own ([IntPtr]::Zero) 'TokkiMascot')) -eq $shown) { return $true }
    Start-Sleep -Milliseconds 100
  }
  $false
}
Step 'maskot tampil dan hilang dari bilah atas' {
  Press 'Tampilkan maskot'; Check (MascotIs $true) 'maskot tampil'
  Press 'Sembunyikan maskot'; Check (MascotIs $false) 'maskot hilang'
  Check (Has 'Tampilkan maskot') 'tulisan tombolnya kembali'
}
function StripIs($shown) {
  foreach ($try in 1..50) {
    $strip = Own ([Native]::FindWindowW('Shell_TrayWnd', $none)) 'TokkiTaskbar'
    if (($strip -ne 0 -and [Native]::IsWindowVisible($strip)) -eq $shown) { return $true }
    Start-Sleep -Milliseconds 100
  }
  $false
}
Step 'teks taskbar menyala dan mati dari halamannya' {
  Press 'Pengaturan'; Press 'Taskbar'
  $switch = 'Tampilkan pemakaian di taskbar'
  if (IsOn $switch) { Press $switch }
  Check (StripIs $false) 'teks taskbar hilang'
  Press $switch; Check (StripIs $true) 'teks taskbar tampil'
  Press 'Kembali'
}
Step 'versi baru dicek dari Tentang' {
  Press 'Pengaturan'; Press 'Tentang'; Press 'Cek pembaruan'
  Check ((Has 'Belum ada versi yang lebih baru') -or (Has 'tersedia')) 'hasil cek versi'
  Press 'Kembali'
}
Step 'rentang waktu memuat ringkasan baru' {
  Press '30 hari'; Check (Has '30 hari sebelumnya') 'pembanding 30 hari'
  Press '7 hari'; Check (Has '7 hari sebelumnya') 'pembanding 7 hari'
}
Step 'pengaturan tersimpan dan terbaca lagi' {
  Press 'Pengaturan'; Press 'Tampilan'
  $before = IsOn 'Samarkan email'
  Press 'Samarkan email'
  Press 'Kembali'
  Press 'Pengaturan'
  Check ((IsOn 'Samarkan email') -ne $before) 'pilihan berubah'
  Press 'Samarkan email'
}
Step 'pencarian pengaturan menerima teks dari luar' {
  $field = (Find 'Cari pengaturan').GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern)
  $field.SetValue('pembaruan')
  Start-Sleep -Milliseconds 400
  Check (-not (All | Where-Object { $_.Current.Name -eq 'Maskot' })) 'hasil disaring'
  $field.SetValue('')
}
Step 'izin Windows terbaca' {
  Press 'Izin Windows'
  Check (Has 'Notifikasi: ') 'status notifikasi'
  Check (Has 'Berjalan saat komputer menyala: ') 'status autostart'
}
Step 'daftar harga memuat model yang dipakai' {
  Press 'Harga model'
  Check (Has 'Ubah harga ') 'baris model'
  Press 'Kembali'
}
Step 'isi di balik dialog tidak ikut dibaca' {
  Press 'Pintasan papan ketik'
  Check (-not (All | Where-Object { $_.Current.Name -eq 'Biaya' })) 'halaman tersembunyi'
  Press 'Tutup'
}
Step 'Enter di pratinjau taskbar membuka pemakaian hari ini' {
  $strip = Own ([Native]::FindWindowW('Shell_TrayWnd', $none)) 'TokkiTaskbar'
  Check ($strip -ne 0) 'teks taskbar tampil'
  Press 'Koneksi'
  [void][Native]::PostMessageW($strip, 0x202, 0, 0)
  $preview = [IntPtr]::Zero
  foreach ($try in 1..40) {
    Start-Sleep -Milliseconds 50
    $preview = Own ([IntPtr]::Zero) 'TokkiPreview'
    if ($preview -ne 0) { break }
  }
  Check ($preview -ne 0) 'pratinjau terbuka'
  Start-Sleep -Milliseconds 600
  foreach ($key in 9, 13) { [void][Native]::PostMessageW($preview, 0x100, [IntPtr]$key, 0) }
  Check (Has 'Tutup rincian') 'rincian hari ini terbuka'
}
Step 'tombol jendela bekerja' {
  Press 'Maksimalkan'; Check ([Native]::IsZoomed($handle)) 'maksimal'
  Press 'Kembalikan ukuran'; Check (-not [Native]::IsZoomed($handle)) 'kembali'
}
Step 'menutup jendela tidak menghentikan pemantauan' {
  $process = $window.Current.ProcessId
  Press 'Tutup jendela'
  Start-Sleep -Milliseconds 800
  Check (-not [Native]::IsWindow($handle)) 'jendela tertutup'
  Check (Get-Process -Id $process -ErrorAction SilentlyContinue) 'proses tetap hidup'
}
