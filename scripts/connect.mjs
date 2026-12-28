/** Uji persetujuan pertama dan koneksi akun. Butuh folder data yang masih kosong. */
import assert from 'node:assert/strict';
import { execSync } from 'node:child_process';
import { setTimeout as sleep } from 'node:timers/promises';
import { byText, click, close, invoke, run, step } from './app.mjs';

const accounts = () => invoke('list_accounts');
const dialog = () => run(`document.querySelector('[role=dialog] h2')?.textContent ?? null`);
const type = (name, value) =>
  run(`(() => { const e = document.querySelector('[role=dialog] [name="${name}"]');
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(e, ${JSON.stringify(value)});
    e.dispatchEvent(new Event('input', { bubbles: true })); })()`);
/** Penulisan bisa menunggu giliran saat pemindaian pertama masih berjalan. */
const until = async (test) => {
  for (let turn = 0; turn < 40; turn++) {
    if (await test()) return;
    await sleep(250);
  }
  assert.fail('hasil yang ditunggu tidak datang');
};
const vault = () => execSync('cmdkey /list', { encoding: 'latin1' }).includes('uji-meteran');

await step('dialog terbuka sendiri dan belum ada akun yang dicek', async () => {
  assert.equal(await dialog(), 'Akun yang ditemukan');
  await sleep(15_000);
  const all = await accounts();
  assert.ok(all.some((account) => account.status === 'pending'));
  assert.ok(all.every((account) => account.checkedAt === null && !account.checkable));
});

await step('cek manual tanpa persetujuan juga ditolak', async () => {
  const [first] = (await accounts()).filter((account) => account.status === 'pending');
  await invoke('check_account', { id: first.id });
  await invoke('check_account', { id: null });
  await sleep(4000);
  assert.ok((await accounts()).every((account) => account.checkedAt === null));
});

await step('hanya akun yang dipilih yang disambungkan', async () => {
  await click(`document.querySelector('[role=dialog] [role=checkbox]')`);
  await click(
    `[...document.querySelectorAll('[role=dialog] li')].find((e) => e.textContent.includes('Dipakai')).querySelector('[role=checkbox]')`,
  );
  await click(byText('[role=dialog] button', 'Sambungkan 1 akun'));
  assert.equal(await dialog(), null);
  await sleep(14_000);
  const all = await accounts();
  assert.deepEqual(
    all.filter((a) => a.allowed).map((a) => a.status),
    ['connected'],
  );
  assert.ok(all.some((account) => account.status === 'declined'));
  assert.equal(all.filter((account) => account.checkedAt).length, 1);
});

await step('kunci API disimpan di brankas sistem dan ditolak penyedia bila salah', async () => {
  await click(byText('[role=radio]', 'Koneksi'));
  await click(byText('main button', 'Hubungkan akun'));
  await click(`document.querySelector('[role=dialog] [role=combobox]')`);
  await click(byText('[role=option]', 'DeepSeek'));
  await type('name', 'uji-meteran');
  await type('key', 'kunci-palsu-untuk-uji');
  await click(byText('[role=dialog] button', 'Simpan dan cek'));
  await sleep(6000);
  const key = (await accounts()).find((account) => account.origin === 'key');
  assert.equal(key.status, 'rejected');
  assert.equal(await run(`document.querySelector('[role=dialog] [name=key]').value`), '');
  assert.ok(vault());
  assert.doesNotMatch(JSON.stringify(await accounts()), /kunci-palsu/);
  await click(`document.querySelector('[role=dialog] [aria-label="Tutup"]')`);
});

await step('memutus akun menghapus kuncinya', async () => {
  await click(`document.querySelector('[aria-label="Putuskan uji-meteran"]')`);
  await click(byText('[role=alertdialog] button', 'Putuskan'));
  await until(async () => !(await accounts()).some((account) => account.origin === 'key'));
  assert.ok(!vault());
});

await step('akun terdeteksi bisa disambungkan lagi dari daftar', async () => {
  const before = (await accounts()).filter((account) => account.allowed).length;
  await click(`document.querySelector('main [aria-label^="Sambungkan "]')`);
  await until(async () => (await accounts()).filter((one) => one.allowed).length === before + 1);
});

close();
