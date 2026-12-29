/**
 * Uji strip taskbar, jendela pratinjau, rincian baris, dan saringan di Windows.
 * Jalankan aplikasinya seperti di `drive.mjs`, dengan folder data yang sudah terisi.
 */
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { setTimeout as sleep } from 'node:timers/promises';
import { byText, click, close, invoke, run, step } from './app.mjs';

const WM_LBUTTONUP = 0x202;
const NATIVE = `Add-Type 'using System;using System.Runtime.InteropServices;public static class N{
[DllImport("user32.dll",CharSet=CharSet.Unicode)]public static extern IntPtr FindWindowW(string c,string t);
[DllImport("user32.dll",CharSet=CharSet.Unicode)]public static extern IntPtr FindWindowExW(IntPtr p,IntPtr a,string c,string t);
[DllImport("user32.dll")]public static extern bool PostMessageW(IntPtr h,uint m,IntPtr w,IntPtr l);
[DllImport("user32.dll",CharSet=CharSet.Unicode)]public static extern int GetWindowTextW(IntPtr h,System.Text.StringBuilder s,int n);}'
$n=[NullString]::Value;$h=[N]::FindWindowExW([N]::FindWindowW('Shell_TrayWnd',$n),[IntPtr]0,'TokkiTaskbar',$n);`;
const native = (code) =>
  execFileSync('powershell', ['-NoProfile', '-Command', NATIVE + code], {
    encoding: 'utf8',
  }).trim();
const stripText = () =>
  native(
    `if($h -ne 0){$t=New-Object Text.StringBuilder 200;[void][N]::GetWindowTextW($h,$t,200);"$t"}`,
  );
const clickStrip = () => native(`[void][N]::PostMessageW($h,${WM_LBUTTONUP},[IntPtr]0,[IntPtr]0)`);
const previews = async () =>
  (await (await fetch('http://127.0.0.1:9333/json')).json()).filter((page) =>
    page.url.endsWith('preview.html'),
  );

const original = await invoke('get_settings');
await invoke('save_settings', { settings: { ...original, language: 'id', taskbar: true } });
await run('localStorage.clear(); location.reload()');
await sleep(2500);

await step('taskbar menampilkan token hari ini', async () => {
  assert.match(stripText(), /^Tokki: [\d.,]+[KMB]? token, /);
});

await step('klik strip membuka pratinjau, klik lagi menutupnya', async () => {
  clickStrip();
  // Diperiksa segera, karena klik di aplikasi lain memang menutupnya.
  for (let turn = 0; turn < 30 && (await previews()).length === 0; turn++) await sleep(100);
  assert.equal((await previews()).length, 1);
  clickStrip();
  await sleep(800);
  assert.equal((await previews()).length, 0);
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
