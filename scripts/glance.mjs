/**
 * Uji strip taskbar, jendela pratinjau, rincian baris, dan saringan di Windows.
 * Jalankan aplikasinya seperti di `drive.mjs`, dengan folder data yang sudah terisi.
 */
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { setTimeout as sleep } from 'node:timers/promises';
import { byText, click, close, invoke, run, step } from './app.mjs';

const NATIVE = `Add-Type 'using System;using System.Runtime.InteropServices;public static class N{
[DllImport("user32.dll",CharSet=CharSet.Unicode)]public static extern IntPtr FindWindowW(string c,string t);
[DllImport("user32.dll",CharSet=CharSet.Unicode)]public static extern IntPtr FindWindowExW(IntPtr p,IntPtr a,string c,string t);
[DllImport("user32.dll")]public static extern bool PostMessageW(IntPtr h,uint m,IntPtr w,IntPtr l);
[DllImport("user32.dll",CharSet=CharSet.Unicode)]public static extern int GetWindowTextW(IntPtr h,System.Text.StringBuilder s,int n);}'
function Send($to,$message,$key=0,$at=0){[void][N]::PostMessageW($to,$message,[IntPtr]$key,[IntPtr]$at)}
function Title($of){$t=New-Object Text.StringBuilder 200;[void][N]::GetWindowTextW($of,$t,200);"$t"}
function Preview{[N]::FindWindowW('TokkiPreview',$n)}
function Strip{Send $h 0x202}
function Wait($open){foreach($i in 1..60){if(((Preview) -ne 0) -eq $open){return};Start-Sleep -m 50};throw "pratinjau: menunggu $open"}
$n=[NullString]::Value;$h=[N]::FindWindowExW([N]::FindWindowW('Shell_TrayWnd',$n),[IntPtr]0,'TokkiTaskbar',$n);`;
const native = (code) =>
  execFileSync('powershell', ['-NoProfile', '-Command', NATIVE + code], {
    encoding: 'utf8',
  }).trim();
const stripText = () => native(`if($h -ne 0){Title $h}`);

const original = await invoke('get_settings');
await invoke('save_settings', { settings: { ...original, language: 'id', taskbar: true } });
await run('localStorage.clear(); location.reload()');
await sleep(2500);

await step('taskbar menampilkan token hari ini', async () => {
  assert.match(stripText(), /^Tokki: [\d.,]+[KMB]? token, /);
});

await step('klik strip membuka pratinjau, klik lagi menutupnya', async () => {
  const title = native(`Strip;Wait $true;Title (Preview);Start-Sleep -m 600;Strip;Wait $false`);
  assert.match(title, /token/i);
});

await step('klik ganda yang cepat hanya membuka satu jendela', async () => {
  const count = native(`Strip;Strip;Wait $true;Start-Sleep -m 600;$c=0;$p=[IntPtr]0
while(($p=[N]::FindWindowExW([IntPtr]0,$p,'TokkiPreview',$n)) -ne 0){$c++};$c
if($c){Send (Preview) 0x10;Wait $false}`);
  assert.ok(Number(count) <= 1, count);
});

// Titik (75, 50) selalu berada di angka hari ini, pada skala layar 100% sampai 200%.
const AT_TOTAL = (50 << 16) | 75;
const opensUsage = async (name, act) =>
  step(name, async () => {
    await click(byText('[role=radio]', 'Koneksi'));
    native(`Strip;Wait $true;Start-Sleep -m 600;$p=Preview;${act};Wait $false`);
    await sleep(600);
    const picked = `document.querySelector('[role=radio][aria-checked=true]').textContent`;
    assert.doesNotMatch(await run(picked), /Koneksi/);
  });
await opensUsage(
  'klik angka di pratinjau membuka rinciannya',
  `Send $p 0x201 1 ${AT_TOTAL};Send $p 0x202 0 ${AT_TOTAL}`,
);
await opensUsage('Tab lalu Enter di pratinjau juga', 'Send $p 0x100 9;Send $p 0x100 13');

await step('Esc menutup pratinjau', async () => {
  native(`Strip;Wait $true;Start-Sleep -m 600;Send (Preview) 0x100 27;Wait $false`);
});

await step('mematikan pengaturan menghilangkan teks dari taskbar', async () => {
  await invoke('save_settings', { settings: { ...original, language: 'id', taskbar: false } });
  await sleep(1500);
  assert.equal(stripText(), '');
});

await step('baris rincian terbuka dan menjumlah dengan benar', async () => {
  const rows = () => run(`document.querySelectorAll('section table tbody tr').length`);
  const before = await rows();
  await click(`document.querySelector('section table tbody [aria-expanded]')`);
  assert.equal(await rows(), before + 1);
  assert.match(
    await run(`document.querySelector('section table').textContent`),
    /Token per permintaan/,
  );
});

await step('saringan mempersempit daftar', async () => {
  await click(byText('[role=radio]', 'Koneksi'));
  const type = (value) =>
    run(`(() => { const e = document.querySelector('main input[type=search]');
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(e, ${JSON.stringify(value)});
      e.dispatchEvent(new Event('input', { bubbles: true })); })()`);
  await type('tidak-ada-akun-ini');
  await sleep(200);
  assert.match(
    await run(`document.querySelector('main').textContent`),
    /Tidak ada akun yang cocok/,
  );
  await type('');
});

await invoke('save_settings', { settings: original });
close();
