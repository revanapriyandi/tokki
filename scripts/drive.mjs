/**
 * Mengendalikan aplikasi asli lewat WebView2 untuk uji tampilan dan aksesibilitas.
 *
 * Jalankan aplikasi dengan:
 *   TOKKI_DATA_DIR=<folder uji>
 *   TOKKI_TEST_WINDOW=web
 *   WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9333
 * lalu: node scripts/drive.mjs <folder hasil>
 */
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { setTimeout as sleep } from 'node:timers/promises';

const out = process.argv[2] ?? 'shots';
mkdirSync(out, { recursive: true });
const pages = await (await fetch('http://127.0.0.1:9333/json')).json();
const socket = new WebSocket(
  pages.find((page) => page.type === 'page' && !/(preview|mascot)\.html$/.test(page.url))
    .webSocketDebuggerUrl,
);
await new Promise((resolve) => socket.addEventListener('open', resolve, { once: true }));

let count = 0;
const waiting = new Map();
const errors = [];
socket.addEventListener('message', ({ data }) => {
  const message = JSON.parse(data);
  if (message.id) waiting.get(message.id)(message.result ?? message);
  if (message.method === 'Runtime.exceptionThrown') {
    errors.push(message.params.exceptionDetails.exception?.description);
  }
});
const send = (method, params = {}) =>
  new Promise((resolve) => {
    waiting.set(++count, resolve);
    socket.send(JSON.stringify({ id: count, method, params }));
  });
const run = async (expression) => {
  const answer = await send('Runtime.evaluate', {
    expression,
    awaitPromise: true,
    returnByValue: true,
    userGesture: true,
  });
  if (answer.exceptionDetails) throw new Error(answer.exceptionDetails.exception.description);
  return answer.result.value;
};
const key = async (name, code = name) => {
  const text = name.length === 1 ? name : name === 'Enter' ? '\r' : undefined;
  const codes = { Tab: 9, Enter: 13, Escape: 27, End: 35, Home: 36, ArrowLeft: 37, ArrowRight: 39 };
  const base = {
    key: name,
    code,
    windowsVirtualKeyCode: codes[name] ?? name.toUpperCase().charCodeAt(0),
  };
  await send('Input.dispatchKeyEvent', { type: 'keyDown', text, ...base });
  await send('Input.dispatchKeyEvent', { type: 'keyUp', ...base });
  await sleep(120);
};
const size = (width, height) =>
  send('Emulation.setDeviceMetricsOverride', {
    width,
    height,
    deviceScaleFactor: 1,
    mobile: false,
  });
const shot = async (name) => {
  await sleep(700);
  const { data } = await send('Page.captureScreenshot', { format: 'png' });
  writeFileSync(`${out}/${name}.png`, Buffer.from(data, 'base64'));
};
const theme = (name) => run(`document.documentElement.dataset.theme = '${name}'`);
const axe = async (name) => {
  const found =
    await run(`axe.run(document, { runOnly: ['wcag2a','wcag2aa','wcag21a','wcag21aa','wcag22aa','best-practice'] })
    .then((r) => r.violations.map((v) => v.id + ' x' + v.nodes.length + ': ' + v.nodes[0].html.slice(0, 160) + ' | ' + v.nodes[0].any.map((a) => a.message).join('; ').slice(0, 200)))`);
  const wide = await run('document.documentElement.scrollWidth - innerWidth');
  console.log(
    `axe ${name}: ${found.length === 0 ? 'bersih' : `\n  ${found.join('\n  ')}`}${wide > 0 ? ` | melebar ${wide}px` : ''}`,
  );
};

await send('Runtime.enable');
await send('Emulation.setFocusEmulationEnabled', { enabled: true });
await size(1240, 860);
await run(readFileSync('node_modules/axe-core/axe.min.js', 'utf8') + ';0');
// Alamat email tidak boleh ikut masuk ke tangkapan layar.
await run(`(async () => { const i = window.__TAURI_INTERNALS__.invoke; const s = await i('get_settings');
  await i('save_settings', { settings: { ...s, hideEmails: true } }); location.reload(); })()`);
await sleep(1800);
await run(readFileSync('node_modules/axe-core/axe.min.js', 'utf8') + ';0');

for (const mode of ['dark', 'light']) {
  await theme(mode);
  for (const [digit, view] of [
    ['1', 'ringkasan'],
    ['2', 'token'],
    ['3', 'biaya'],
    ['4', 'limit'],
    ['5', 'koneksi'],
    ['6', 'konteks'],
  ]) {
    await run('document.activeElement.blur()');
    await key(digit);
    await shot(`${mode}-${view}`);
    await axe(`${mode} ${view}`);
  }
}

await theme('dark');
await run('document.activeElement.blur()');
await key('2');
await sleep(700);
await run(`document.querySelector('[role=slider]').focus()`);
await key('End');
await key('ArrowLeft');
console.log('slider:', await run(`document.querySelector('[role=slider]').ariaValueText`));
await shot('dark-tooltip');
await key('Enter');
await sleep(500);
await shot('dark-per-jam');
console.log('rincian hari:', await run(`document.querySelector('main button').textContent`));
await run('document.activeElement.blur()');
await key('Escape');
await sleep(1500);
console.log('kembali ke rentang:', await run(`document.querySelector('figcaption').textContent`));

for (const [name, digit] of [
  ['pengaturan', ','],
  ['pintasan', '?'],
]) {
  await run('document.activeElement.blur()');
  await key(digit);
  await shot(`dark-${name}`);
  const trapped = await run(
    `document.querySelector('[role=dialog]').contains(document.activeElement)`,
  );
  await axe(name);
  await key('Escape');
  await sleep(300);
  console.log(
    `${name}: fokus di dalam ${trapped}, tertutup ${await run(`!document.querySelector('[role=dialog]')`)}`,
  );
}

await run('document.activeElement.blur()');
await key('5');
await run(
  `[...document.querySelectorAll('main button')].find((e) => e.textContent.includes('Hubungkan akun')).click()`,
);
await shot('dark-hubungkan');
await axe('hubungkan');
await key('Escape');
await sleep(300);

// Ukuran jendela terkecil yang diizinkan.
await size(1100, 640);
for (const [digit, view] of [
  ['1', 'ringkasan'],
  ['2', 'token'],
  ['4', 'limit'],
  ['5', 'koneksi'],
  ['6', 'konteks'],
]) {
  await run('document.activeElement.blur()');
  await key(digit);
  await shot(`kecil-${view}`);
  await axe(`kecil ${view}`);
}
const small = await run(
  `[...document.querySelectorAll('button,a,input,[role=switch]')].filter((e) => { const b = e.getBoundingClientRect(); return b.width && (b.width < 24 || b.height < 24); }).map((e) => e.outerHTML.slice(0, 90))`,
);
console.log('target di bawah 24px:', small);
console.log('galat halaman:', errors);
await send('Emulation.clearDeviceMetricsOverride');
socket.close();
