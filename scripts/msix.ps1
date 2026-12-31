# Membungkus tokki.exe menjadi paket Microsoft Store. Store yang menandatanganinya, jadi hasilnya belum
# bisa dipasang langsung. Jalankan `npx tauri build --no-bundle` lebih dulu.
$ErrorActionPreference = 'Stop'
$root = Join-Path $PSScriptRoot '..\src-tauri'
$version = (Get-Content "$root\tauri.conf.json" -Raw | ConvertFrom-Json).version
$tools = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\makeappx.exe" |
    Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1 -ExpandProperty DirectoryName
$out = "$root\target\msix"
$folder = "$out\isi"
Remove-Item $out -Recurse -Force -ErrorAction Ignore
New-Item -ItemType Directory $folder | Out-Null
Copy-Item "$root\target\release\tokki.exe" $folder
Copy-Item "$root\store\images" $folder -Recurse
(Get-Content "$root\store\AppxManifest.xml" -Raw).Replace('"VERSION"', "`"$version.0`"") |
    Set-Content "$folder\AppxManifest.xml" -Encoding utf8

function Invoke-Tool($name) {
    & "$tools\$name.exe" @args | Out-Null
    if ($LASTEXITCODE) { throw "$name gagal: $LASTEXITCODE" }
}
# Daftar gambar per ukuran layar, supaya ikon di taskbar tajam dan tanpa kotak latar.
Invoke-Tool makepri createconfig /cf "$out\pri.xml" /dq en-US /o
# Tanpa ini, gambar untuk layar 200% dipisah ke paket lain yang tidak pernah dibuat.
$config = [xml](Get-Content "$out\pri.xml" -Raw)
$config.SelectNodes('//packaging') | ForEach-Object { [void]$_.ParentNode.RemoveChild($_) }
$config.Save("$out\pri.xml")
Invoke-Tool makepri new /pr $folder /cf "$out\pri.xml" /of "$folder\resources.pri" /mn "$folder\AppxManifest.xml" /o
Invoke-Tool makeappx pack /d $folder /p "$out\Tokki_${version}_x64.msix" /o
Get-Item "$out\Tokki_${version}_x64.msix"
