/**
 * Uji maskot di desktop. Jalankan aplikasi dengan `--hidden` tanpa TOKKI_TEST_WINDOW, dan pengaturan
 * `mascot` bernilai `hidden`, supaya hanya jendela maskot yang ada.
 */
import assert from 'node:assert/strict';
import { setTimeout as sleep } from 'node:timers/promises';
import { click, close, invoke, run, step } from './app.mjs';

const place = () =>
  run(
    '[screenX * devicePixelRatio, screenY * devicePixelRatio, innerWidth, innerHeight].map(Math.round)',
  );
const button = `document.querySelector('main > button')`;

await step('maskot tampil dan tergambar', async () => {
  await sleep(2500);
  assert.equal(await run('document.visibilityState'), 'visible');
  assert.ok(await run(`document.querySelector('canvas').width > 100`));
});

await step('klik membuka informasi tanpa memindahkan maskot', async () => {
  const before = await place();
  await click(button);
  await sleep(600);
  const opened = await place();
  assert.ok(opened[3] > before[3] + 150, 'jendela membesar');
  assert.match(await run(`document.querySelector('section').textContent`), /token/);
  const scale = await run('devicePixelRatio');
  const bottom = ([, y, , height]) => y + height * scale;
  assert.ok(Math.abs(bottom(opened) - bottom(before)) <= 3, 'kakinya tetap di tempat');
  await click(button);
  await sleep(600);
  assert.equal((await place())[3], before[3]);
});

await step('berjalan lalu berhenti di dalam layar', async () => {
  const before = await place();
  const direction = before[0] > 600 ? -150 : 150;
  assert.equal(await invoke('mascot_walk', { distance: direction }), true);
  await sleep(300);
  const after = await place();
  assert.ok(Math.abs(after[0] - before[0]) > 80);
  assert.equal(after[1], before[1]);
  await invoke('mascot_walk', { distance: 1e9 });
  const edge = await place();
  assert.ok(
    edge[0] / (await run('devicePixelRatio')) + edge[2] <= (await run('screen.availWidth')) + 2,
  );
});

await step('gambar rusak ditolak', async () => {
  await assert.rejects(invoke('save_mascot_image', { data: 'PHN2Zz4=' }), /imageInvalid/);
});

close();
