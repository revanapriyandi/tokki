/**
 * Uji pindah akun, deteksi alat yang bekerja, dan sinkronisasi dengan login tiruan.
 *
 * Jangan pernah menjalankannya terhadap folder rumah asli. Skrip ini membuat sendiri folder rumahnya:
 *   node scripts/accounts.mjs siapkan <folder>
 * lalu jalankan aplikasi dengan TOKKI_HOME=<folder>/rumah dan TOKKI_DATA_DIR=<folder>/data, dan:
 *   node scripts/accounts.mjs uji <folder>
 */
import assert from 'node:assert/strict';
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const [, , mode, folder] = process.argv;
const home = join(folder, 'rumah');
const path = (name) => join(home, name);
const put = (name, value) => {
  mkdirSync(dirname(path(name)), { recursive: true });
  writeFileSync(path(name), JSON.stringify(value));
};
const get = (name) => JSON.parse(readFileSync(path(name), 'utf8'));
const jwt = (claims) => `h.${Buffer.from(JSON.stringify(claims)).toString('base64url')}.s`;
const codex = (name, issued) => ({
  id_token: jwt({ email: `${name}@contoh.id` }),
  access_token: jwt({ exp: 9_999_999_999, iat: issued }),
  refresh_token: `segar-${name}`,
  account_id: name,
});
const reply = (id, model) =>
  `${JSON.stringify({
    type: 'assistant',
    timestamp: new Date().toISOString(),
    sessionId: 's',
    cwd: '/kerja/toko',
    message: { id, model, usage: { input_tokens: 1000, output_tokens: 500 } },
  })}\n`;

if (mode === 'siapkan') {
  assert.ok(!existsSync(home), 'folder uji harus baru');
  put('.codex/auth.json', { tokens: codex('utama', 1) });
  put('.codex-switcher/accounts.json', { accounts: [{ auth_data: codex('cadangan', 1) }] });
  put('.claude/.credentials.json', {
    mcpOAuth: { figma: { token: 'jangan-hilang' } },
    claudeAiOauth: { accessToken: 'a', refreshToken: 'a', expiresAt: 9e12, accountUuid: 'a' },
  });
  put('.claude.json', {
    projects: { x: 1 },
    oauthAccount: { emailAddress: 'a@contoh.id', accountUuid: 'a' },
  });
  mkdirSync(path('.claude/projects/toko'), { recursive: true });
  writeFileSync(path('.claude/projects/toko/s.jsonl'), reply('m1', 'claude-opus-5-6'));
  mkdirSync(path('.gemini/tmp/toko/chats'), { recursive: true });
  writeFileSync(path('.gemini/tmp/toko/.project_root'), '/kerja/toko');
  writeFileSync(
    path('.gemini/tmp/toko/chats/session-1.jsonl'),
    `${JSON.stringify({ sessionId: 'g', projectHash: 'h', kind: 'main' })}\n${JSON.stringify({
      id: 'g1',
      timestamp: new Date().toISOString(),
      type: 'gemini',
      model: 'gemini-3.8-flash',
      tokens: { input: 100, output: 20, cached: 40, thoughts: 5, tool: 0, total: 125 },
    })}\n`,
  );
  process.exit();
}

const { byText, click, close, invoke, run, step } = await import('./app.mjs');
const until = async (test, what) => {
  for (let turn = 0; turn < 60; turn++) {
    if (await test()) return;
    await sleep(150);
  }
  assert.fail(what);
};
const accounts = () => invoke('list_accounts');
// Pengaman: login asli tidak boleh pernah diganti oleh uji ini.
assert.ok(
  (await accounts()).every((one) => one.email.endsWith('@contoh.id')),
  'aplikasi tidak memakai folder rumah tiruan',
);
const settings = await invoke('get_settings');
await invoke('save_settings', {
  settings: {
    ...settings,
    language: 'id',
    autoCheck: false,
    notify: false,
    mascot: 'off',
    scanSeconds: 10,
  },
});
await invoke('decide_accounts', { allowed: [], declined: (await accounts()).map((one) => one.id) });
await run('localStorage.clear(); location.reload()');
await sleep(2000);

await step('alat yang bekerja dikenali dari log, bukan dari akun yang masuk', async () => {
  const live = (await invoke('live_tools')).map((one) => one.tool).toSorted();
  assert.deepEqual(live, ['claude', 'gemini'], 'Codex sudah masuk tetapi tidak sedang dipakai');
  const text = await run(`document.querySelector('footer').textContent`);
  assert.ok(text.includes('Claude Code') && text.includes('Gemini CLI') && !text.includes('Codex'));
});

await step('klik alat yang bekerja membuka pemakaiannya', async () => {
  await click(byText('footer button', 'Gemini CLI'));
  await sleep(500);
  assert.equal(
    await run(`document.querySelector('[aria-label="Alat"]').textContent`),
    'Gemini CLI',
  );
  assert.match(await run(`document.querySelector('h1').textContent`), /^125/);
});

await step('baris di pratinjau membuka jendela utama di tempatnya', async () => {
  await invoke('open_view', { destination: { view: 'limits', tool: null, day: null } });
  await until(() => run(`localStorage.getItem('view') === 'limits'`), 'tampilan tidak berpindah');
});

await step('log baru terbaca sendiri tanpa diminta', async () => {
  const total = async () =>
    (
      await invoke('usage_summary', {
        filter: { days: 1, day: null, tool: 'claude', project: null },
      })
    ).totals.tokens;
  const before = await total();
  appendFileSync(path('.claude/projects/toko/s.jsonl'), reply('m2', 'claude-opus-5-6'));
  for (let turn = 0; turn < 90 && (await total()) === before; turn++) await sleep(250);
  assert.equal(await total(), before + 1500);
});

await step('pindah akun Codex mengganti login dan menyimpan yang lama', async () => {
  await click(byText('[role=radio]', 'Koneksi'));
  const use = `document.querySelector('main [aria-label^="Pakai cadangan@contoh.id"]')`;
  await until(() => run(`!!${use}`), 'daftar akun belum tampil');
  await click(use);
  assert.match(
    await run(`document.querySelector('[role=alertdialog]').textContent`),
    /Tutup dulu sesi Codex/,
  );
  await click(byText('[role=alertdialog] button', 'Pakai akun ini'));
  await until(
    () => get('.codex/auth.json').tokens.refresh_token === 'segar-cadangan',
    'login tetap',
  );
  const all = (await accounts()).filter((one) => one.tool === 'codex');
  assert.deepEqual(all.map((one) => [one.email, one.active, one.switchable]).toSorted(), [
    ['cadangan@contoh.id', true, false],
    ['utama@contoh.id', false, true],
  ]);
  await invoke('switch_account', { id: all.find((one) => !one.active).id });
  assert.equal(get('.codex/auth.json').tokens.refresh_token, 'segar-utama');
});

await step('akun di Claude Desktop dikenali dari lognya', async () => {
  put('Claude/config.json', { lastKnownAccountUuid: 'd' });
  mkdirSync(path('Claude/claude-code-sessions/d'), { recursive: true });
  const line = JSON.parse(reply('m3', 'claude-opus-5-6'));
  appendFileSync(
    path('.claude/projects/toko/s.jsonl'),
    `${JSON.stringify({ ...line, entrypoint: 'claude-desktop' })}\n`,
  );
  const active = async () =>
    (await accounts()).filter((one) => one.tool === 'claude' && one.active).map((one) => one.id);
  // Terminal juga baru bekerja, jadi keduanya terhitung sedang dipakai.
  await until(async () => (await active()).includes('claude:d'), 'Claude Desktop tidak dikenali');
  assert.deepEqual((await active()).toSorted(), ['claude:a', 'claude:d']);
});

await step('login konektor Claude Code tidak tersentuh', async () => {
  const saved = get('.claude/.credentials.json');
  assert.equal(saved.mcpOAuth.figma.token, 'jangan-hilang');
  assert.equal(get('.claude.json').projects.x, 1);
});

await step('akun yang dihapus hilang, loginnya utuh, dan bisa dikembalikan', async () => {
  const emails = async () => (await accounts()).map((one) => one.email);
  await click(`document.querySelector('main [aria-label="Hapus cadangan@contoh.id"]')`);
  await click(byText('[role=alertdialog] button', 'Hapus'));
  await until(async () => !(await emails()).includes('cadangan@contoh.id'), 'akun masih ada');
  assert.equal(get('.codex-switcher/accounts.json').accounts.length, 1);
  await until(
    () => run(`document.querySelector('main').textContent.includes('Kembalikan 1 akun')`),
    'tidak ada jalan kembali',
  );
  await click(byText('main button', 'Kembalikan 1 akun yang dihapus'));
  await until(async () => (await emails()).includes('cadangan@contoh.id'), 'akun tidak kembali');
});

await step('alat dan server bisa diputuskan lalu ditambahkan lagi', async () => {
  const off = async () => (await invoke('get_settings')).disabledSources;
  for (const [name, key] of [
    ['Codex', 'codex'],
    ['Ollama', 'port:11434'],
  ]) {
    const button = (text) => `[...document.querySelectorAll('main button')].filter((e) =>
      e.getAttribute('aria-label') === '${text} ${name}').at(-1)`;
    await click(button('Putuskan'));
    await until(async () => (await off()).includes(key), `${name} tidak terputus`);
    await click(button('Tambahkan'));
    await until(async () => !(await off()).includes(key), `${name} tidak kembali`);
  }
});

await step('harga diambil dari daftar terbaru', async () => {
  await click(`document.querySelector('[aria-label="Pengaturan"]')`);
  await click(byText('[role=dialog] [role=radio]', 'Harga model'));
  await click(byText('[role=dialog] button', 'Sinkronkan harga'));
  await until(async () => (await invoke('prices_updated_at')) !== null, 'harga tidak terambil');
});

await step('setiap tab pengaturan terbuka dan maskot hanya dimuat di tabnya', async () => {
  for (const tab of ['Umum', 'Sinkronisasi', 'Cek akun', 'Pemberitahuan', 'Harga model']) {
    await click(byText('[role=dialog] [role=radio]', tab));
    assert.equal(await run(`document.querySelectorAll('[role=dialog] canvas').length`), 0, tab);
    await until(() => run(`document.querySelectorAll('[role=dialog] h3').length > 0`), tab);
  }
});

await step('pencarian pengaturan menemukan kategorinya', async () => {
  await run(`(() => { const e = document.querySelector('[role=dialog] input[type=search]');
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(e, 'anggaran');
    e.dispatchEvent(new Event('input', { bubbles: true })); })()`);
  await sleep(200);
  const found = await run(
    `[...document.querySelectorAll('[role=dialog] [role=radiogroup][aria-label="Bagian pengaturan"] [role=radio]')].map((e) => e.textContent).join()`,
  );
  assert.match(found, /^Pemberitahuan.*[Aa]nggaran/);
  await run(`(() => { const e = document.querySelector('[role=dialog] input[type=search]');
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(e, '');
    e.dispatchEvent(new Event('input', { bubbles: true })); })()`);
});

await step('sumber bisa dimatikan', async () => {
  await click(byText('[role=dialog] [role=radio]', 'Sinkronisasi'));
  await until(
    () => run(`!!document.querySelector('[aria-label="Baca log Gemini CLI"]')`),
    'daftar',
  );
  await click(`document.querySelector('[aria-label="Baca log Gemini CLI"]')`);
  await until(
    async () => (await invoke('get_settings')).disabledSources.includes('gemini'),
    'pilihan tidak tersimpan',
  );
});

close();
