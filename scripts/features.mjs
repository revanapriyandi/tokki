/** Uji fitur lanjutan: palet perintah, sesi, jam tersibuk, anggaran, dan tren limit. */
import assert from 'node:assert/strict';
import { setTimeout as sleep } from 'node:timers/promises';
import { byText, click, close, invoke, run, send, step } from './app.mjs';

const key = (name, modifiers = 0) =>
  ['keyDown', 'keyUp'].reduce(
    (before, type) =>
      before.then(() =>
        send('Input.dispatchKeyEvent', {
          type,
          modifiers,
          key: name,
          code: name.length === 1 ? `Key${name.toUpperCase()}` : name,
          windowsVirtualKeyCode: name === 'Enter' ? 13 : name.toUpperCase().charCodeAt(0),
          text: type === 'keyDown' && name === 'Enter' ? '\r' : undefined,
        }),
      ),
    Promise.resolve(),
  );
const heading = () => run(`document.querySelector('h1').textContent`);
const CTRL = 2;

const original = await invoke('get_settings');
await invoke('save_settings', {
  settings: { ...original, language: 'id', hideEmails: true, monthlyBudget: 5000 },
});
await run('localStorage.clear(); location.reload()');
await sleep(1800);

await step('palet perintah membuka tampilan lewat papan ketik', async () => {
  await key('k', CTRL);
  await sleep(300);
  await send('Input.insertText', { text: 'limit' });
  await sleep(300);
  await key('Enter');
  await sleep(500);
  assert.equal(await run(`!!document.querySelector('[cmdk-root]')`), false);
  assert.match(await heading(), /batas|akun|limit/i);
});

await step('tampilan terakhir diingat setelah jendela dibuat ulang', async () => {
  await run('location.reload()');
  await sleep(1500);
  assert.equal(await run(`localStorage.getItem('view')`), 'limits');
  assert.match(await heading(), /batas|akun|limit/i);
});

await step('rincian sesi dan jam tersibuk sejalan dengan total', async () => {
  const filter = { days: 7, day: null, tool: null, project: null };
  const summary = await invoke('usage_summary', { filter });
  const active = summary.activity.flat().reduce((sum, hour) => sum + hour.tokens, 0);
  assert.equal(active, summary.totals.tokens);
  assert.ok(summary.topSessions.length > 0 && summary.topSessions.length <= 50);
  await click(byText('[role=radio]', 'Token'));
  await click(byText('[role=radio]', 'Sesi'));
  assert.ok(await run(`document.querySelectorAll('section table tbody tr').length > 0`));
  assert.ok(await run(`document.querySelector('[role=img][aria-label^="Jam tersibuk"]') !== null`));
});

await step('anggaran bulan ini tampil di Biaya', async () => {
  await click(byText('[role=radio]', 'Biaya'));
  for (
    let turn = 0;
    turn < 30 && !(await run(`!!document.querySelector('[role=meter]')`));
    turn++
  ) {
    await sleep(100);
  }
  const text = await run(`document.querySelector('[role=meter]').ariaValueText`);
  assert.match(text, /5\.000,00/);
  const cost = await invoke('month_cost');
  assert.ok(cost > 0);
});

await step('antarmuka tidak bisa memanggil fungsi sistem lain', async () => {
  for (const command of [
    'plugin:opener|open_url',
    'plugin:dialog|open',
    'plugin:autostart|enable',
  ]) {
    await assert.rejects(invoke(command, { url: 'https://example.com', options: {} }));
  }
});

await invoke('save_settings', { settings: original });
close();
