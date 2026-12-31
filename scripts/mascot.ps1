# Uji maskot native lewat UI Automation dan pesan Windows. Jalankan aplikasinya dengan `--hidden`, bahasa Indonesia,
# dan maskot yang muncul saat Tokki ditutup. Kursor sempat digerakkan kurang dari satu detik untuk menguji geseran.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type @'
using System; using System.Runtime.InteropServices;
public struct Box { public int L, T, R, B; }
public struct Spot { public int X, Y; }
public static class Native {
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowW(string c, string t);
  [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out Box b);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern bool GetCursorPos(out Spot p);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
}
'@
[Native]::SetProcessDPIAware() | Out-Null
$none = [NullString]::Value
function Window($class) { [Native]::FindWindowW($class, $none) }
function Until($test, $text) {
  foreach ($try in 1..60) { if (& $test) { return }; Start-Sleep -Milliseconds 100 }
  throw "gagal: $text"
}
function Names($handle) {
  $root = [Windows.Automation.AutomationElement]::FromHandle($handle)
  $root.FindAll('Descendants', [Windows.Automation.Condition]::TrueCondition) | ForEach-Object { $_.Current.Name }
}
function Press($handle, $name) {
  $root = [Windows.Automation.AutomationElement]::FromHandle($handle)
  $is = [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::NameProperty, $name)
  foreach ($try in 1..30) {
    $one = $root.FindFirst('Descendants', $is)
    $pattern = $null
    if ($one -and $one.TryGetCurrentPattern([Windows.Automation.InvokePattern]::Pattern, [ref]$pattern)) { return $pattern.Invoke() }
    if ($one) { return $one.GetCurrentPattern([Windows.Automation.ExpandCollapsePattern]::Pattern).Expand() }
    Start-Sleep -Milliseconds 100
  }
  throw "tidak ada: $name"
}
function Click($handle) {
  [Native]::PostMessageW($handle, 0x201, 1, 0) | Out-Null
  [Native]::PostMessageW($handle, 0x202, 0, 0) | Out-Null
}
function Box($handle) { $box = [Box]::new(); [Native]::GetWindowRect($handle, [ref]$box) | Out-Null; $box }
function Step($name, $test) { & $test; "lulus: $name" }

$mascot = 'TokkiMascot'; $info = 'TokkiMascotInfo'; $label = 'Maskot Tokki. Klik untuk melihat pemakaian.'
Until { (Window $mascot) -ne 0 -and [Native]::IsWindowVisible((Window $mascot)) } 'maskot tampil'
$handle = Window $mascot

Step 'maskot dikenal pembaca layar sebagai tombol' { Until { (Names $handle) -contains $label } 'nama maskot' }
Step 'klik membuka info, klik lagi menutupnya' {
  Click $handle
  Until { (Window $info) -ne 0 } 'info terbuka'
  Until { (Names (Window $info)) -like '*token, 24 jam terakhir*' } 'isi info'
  if (-not ((Names (Window $info)) -like 'Don: *')) { throw 'ucapan maskot tidak ada' }
  $above = Box (Window $info); $below = Box $handle
  if ($above.B -gt $below.B) { throw 'info menutupi maskot' }
  Click $handle
  Until { (Window $info) -eq 0 } 'info tertutup'
}
Step 'pembaca layar bisa membuka info dan Esc menutupnya' {
  Press $handle $label
  Until { (Window $info) -ne 0 } 'info terbuka'
  [Native]::PostMessageW((Window $info), 0x100, 0x1B, 0) | Out-Null
  Until { (Window $info) -eq 0 } 'info tertutup'
}
Step 'daftar perintah terbuka, menyaring berkas desktop, dan bisa ditutup' {
  Click $handle
  Until { (Window $info) -ne 0 } 'info terbuka'
  Press (Window $info) 'Suruh maskot'
  Until { (Names (Window $info)) -contains 'Rapikan ikon desktop' } 'perintah merapikan'
  Until { @((Names (Window $info)) -like 'Buka *').Count -gt 0 } 'berkas di desktop'
  Press (Window $info) 'Kembali'
  Until { (Names (Window $info)) -contains 'Buka Tokki' } 'kembali ke info'
  Click $handle
  Until { (Window $info) -eq 0 } 'info tertutup'
}
Step 'geseran mengangkat maskot, lalu ia jatuh dan mendarat' {
  $back = [Spot]::new(); [Native]::GetCursorPos([ref]$back) | Out-Null
  $before = Box $handle
  $x = [int](($before.L + $before.R) / 2); $y = [int]($before.T + ($before.B - $before.T) * 0.7)
  if (-not [Native]::SetCursorPos($x, $y)) { return 'dilewati: layar terkunci' }
  [Native]::PostMessageW($handle, 0x201, 1, 0) | Out-Null
  Start-Sleep -Milliseconds 60
  foreach ($step in 1..15) {
    [Native]::SetCursorPos($x - $step * 20, $y - $step * 8) | Out-Null
    [Native]::PostMessageW($handle, 0x200, 1, 0) | Out-Null
    Start-Sleep -Milliseconds 16
  }
  [Native]::PostMessageW($handle, 0x202, 0, 0) | Out-Null
  [Native]::SetCursorPos($back.X, $back.Y) | Out-Null
  $held = Box $handle
  if ([Math]::Abs($before.L - $held.L - 300) -gt 3) { throw "bergeser $($before.L - $held.L)" }
  Start-Sleep -Milliseconds 1500
  $after = Box $handle
  if ($after.T -lt $held.T - 3 -or [Math]::Abs($held.L - $after.L) -gt 3) { throw "mendarat di $($after.L), $($after.T)" }
  if ((Window $info) -ne 0) { throw 'geseran dianggap klik' }
}
$place = Box $handle
Step 'Buka Tokki menampilkan jendela utama dan maskot pergi' {
  Click $handle
  Until { (Window $info) -ne 0 } 'info terbuka'
  Press (Window $info) 'Buka Tokki'
  Until { (Window 'TokkiMain') -ne 0 -and [Native]::IsWindowVisible((Window 'TokkiMain')) } 'jendela utama'
  Until { (Window $mascot) -eq 0 } 'maskot pergi'
}
Step 'maskot kembali saat jendela utama ditutup, di tempat yang sama' {
  [Native]::PostMessageW((Window 'TokkiMain'), 0x10, 0, 0) | Out-Null
  Until { (Window $mascot) -ne 0 -and [Native]::IsWindowVisible((Window $mascot)) } 'maskot kembali'
  $now = Box (Window $mascot)
  if ($now.L -ne $place.L -or $now.T -ne $place.T) { throw "pindah ke $($now.L), $($now.T)" }
}
Step 'Sembunyikan menutup maskot' {
  Click (Window $mascot)
  Until { (Window $info) -ne 0 } 'info terbuka'
  Press (Window $info) 'Sembunyikan'
  Until { (Window $mascot) -eq 0 } 'maskot hilang'
}
