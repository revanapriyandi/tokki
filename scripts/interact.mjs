/**
 * Uji alur nyata di aplikasi asli. Cara menjalankan aplikasinya ada di `drive.mjs`.
 * Jalankan `connect.mjs` lebih dulu bila memakai folder data kosong.
 */
import assert from 'node:assert/strict';
import { setTimeout as sleep } from 'node:timers/promises';
import { byText, click, close, invoke, run, step } from './app.mjs';

const original = await invoke('get_settings');
await invoke('save_settings', { settings: { ...original, language: 'id', hideEmails: true } });
await run('localStorage.clear(); location.reload()');
await sleep(1500);
const headline = () => run(`document.querySelector('h1').textContent`);

await step('scrollbar hanya terlihat saat digulir', async () => {
  const shown = () => run(`document.querySelector('main').hasAttribute('data-scrolling')`);
  assert.equal(
    await run(`getComputedStyle(document.querySelector('main'), '::-webkit-scrollbar').width`),
    '8px',
  );
  assert.equal(await shown(), false);
  await run(`document.querySelector('main').scrollBy(0, 200)`);
  await sleep(200);
  assert.equal(await shown(), true);
  await sleep(1500);
  assert.equal(await shown(), false);
  await run(`document.querySelector('main').scrollTo(0, 0)`);
});

await step('filter alat dari daftar mengubah angka utama', async () => {
  const before = await headline();
  await click(byText('main button[aria-pressed]', 'Codex'));
  assert.notEqual(await headline(), before);
  assert.equal(await run(`document.querySelector('[aria-label="Alat"]').textContent`), 'Codex');
  await click(byText('main button[aria-pressed]', 'Codex'));
  assert.equal(await headline(), before);
});

await step('rentang 90 hari dan tabel', async () => {
  await click(byText('[role=radio]', '90 hari'));
  await click(byText('[role=radio]', 'Tabel'));
  assert.equal(await run(`document.querySelectorAll('figure tbody tr').length`), 90);
  await click(byText('[role=radio]', 'Grafik'));
});

await step('klik proyek menyaring halaman', async () => {
  await click(byText('[role=radio]', 'Proyek'));
  const name = await run(`document.querySelector('section table tbody button').textContent`);
  await click(`document.querySelector('section table tbody button')`);
  assert.equal(await run(`document.querySelector('[aria-label="Proyek"]').textContent`), name);
});

await step('menu pilihan bekerja', async () => {
  await click(`document.querySelector('[aria-label="Proyek"]')`);
  await click(byText('[role=option]', 'Semua proyek'));
  assert.equal(
    await run(`document.querySelector('[aria-label="Proyek"]').textContent`),
    'Semua proyek',
  );
});

await step('harga model kustom masuk hitungan', async () => {
  const filter = { days: 90, day: null, tool: null, project: null };
  const before = await invoke('usage_summary', { filter });
  const model = before.models.find((group) => group.unpricedTokens > 0);
  assert.ok(model, 'butuh model tanpa harga');
  const settings = await invoke('get_settings');
  const price = { input: 1, output: 1, cacheRead: 1, cacheWrite5m: 1, cacheWrite1h: 1 };
  await invoke('save_settings', { settings: { ...settings, prices: { [model.name]: price } } });
  const after = await invoke('usage_summary', { filter });
  const expected = before.models
    .filter((group) => group.name === model.name)
    .reduce((sum, group) => sum + group.unpricedTokens / 1e6, 0);
  assert.ok(Math.abs(after.totals.cost - before.totals.cost - expected) < 0.01);
  await invoke('save_settings', { settings });
});

await step('interval terlalu rapat ditolak', async () => {
  const settings = await invoke('get_settings');
  const saved = await invoke('save_settings', {
    settings: { ...settings, intervalMinutes: 1, gapSeconds: 0 },
  });
  assert.deepEqual([saved.intervalMinutes, saved.gapSeconds], [30, 30]);
  await invoke('save_settings', { settings });
});

await step('cek manual memperbarui akun aktif', async () => {
  await click(byText('[role=radio]', 'Koneksi'));
  const active = async () =>
    (await invoke('list_accounts')).find((a) => a.active && a.tool === 'codex');
  const before = (await active()).checkedAt ?? 0;
  await click(
    `[...document.querySelectorAll('main li')].find((e) => /Codex.*Sedang masuk/.test(e.textContent)).querySelector('button:not([role])')`,
  );
  await sleep(6000);
  const after = await active();
  assert.ok(after.checkedAt > before);
  assert.equal(after.status, 'connected');
});

await step('sakelar cek otomatis tersimpan', async () => {
  const finder = `document.querySelector('main [role=switch]:not(:disabled)')`;
  await click(finder);
  assert.equal(await run(`${finder}.ariaChecked`), 'false');
  assert.equal((await invoke('list_accounts')).filter((account) => !account.autoCheck).length, 1);
  await click(finder);
  assert.equal(await run(`${finder}.ariaChecked`), 'true');
});

await step('kredensial tidak pernah sampai ke antarmuka', async () => {
  const text = JSON.stringify(await invoke('list_accounts'));
  assert.doesNotMatch(text, /eyJ|sk-ant|Bearer|refresh/i);
});

await step('bahasa Inggris langsung berlaku', async () => {
  await click(`document.querySelector('[aria-label="Pengaturan"]')`);
  await click(`document.querySelector('[role=dialog] [aria-label="Bahasa"]')`);
  await click(byText('[role=option]', 'English'));
  assert.equal(await run(`document.querySelector('[role=dialog] h2').textContent`), 'Settings');
  assert.equal(await run('document.documentElement.lang'), 'en');
});

await invoke('save_settings', { settings: original });
await run('location.reload()');
close();
