/** Kendali aplikasi asli lewat WebView2, dipakai oleh `interact.mjs` dan `connect.mjs`. */
import { setTimeout as sleep } from 'node:timers/promises';

const pages = await (await fetch('http://127.0.0.1:9333/json')).json();
const windows = pages.filter((page) => page.type === 'page' && !page.url.endsWith('preview.html'));
// Jendela utama didahulukan. Maskot hanya dipakai bila memang sendirian.
const target = windows.find((page) => !page.url.endsWith('mascot.html')) ?? windows[0];
const socket = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((resolve) => socket.addEventListener('open', resolve, { once: true }));
let count = 0;
const waiting = new Map();
socket.addEventListener('message', ({ data }) => {
  const message = JSON.parse(data);
  if (message.id) waiting.get(message.id)(message.result);
});
export const send = (method, params = {}) =>
  new Promise((resolve) => {
    waiting.set(++count, resolve);
    socket.send(JSON.stringify({ id: count, method, params }));
  });
export const run = async (expression) => {
  const answer = await send('Runtime.evaluate', {
    expression,
    awaitPromise: true,
    returnByValue: true,
  });
  if (answer.exceptionDetails) {
    const { description, value } = answer.exceptionDetails.exception;
    throw new Error(description ?? String(value));
  }
  return answer.result.value;
};
export const invoke = (command, args = {}) =>
  run(`window.__TAURI_INTERNALS__.invoke('${command}', ${JSON.stringify(args)})`);
/** Klik memakai pointer sungguhan supaya elemen yang tertutup ikut ketahuan. */
export const click = async (finder) => {
  const point = await run(`(() => { const e = ${finder}; e.scrollIntoView({ block: 'center' });
    const b = e.getBoundingClientRect(); return [b.x + b.width / 2, b.y + b.height / 2]; })()`);
  const at = { x: point[0], y: point[1], button: 'left', clickCount: 1 };
  await send('Input.dispatchMouseEvent', { type: 'mousePressed', ...at });
  await send('Input.dispatchMouseEvent', { type: 'mouseReleased', ...at });
  await sleep(400);
  for (
    let turn = 0;
    turn < 30 && (await run(`!!document.querySelector('[aria-busy=true]')`));
    turn++
  ) {
    await sleep(100);
  }
};
export const byText = (selector, text) =>
  `[...document.querySelectorAll('${selector}')].find((e) => e.textContent.includes(${JSON.stringify(text)}))`;
export const step = async (name, test) => {
  await test();
  console.log(`lulus: ${name}`);
};
export const close = () => socket.close();

// Aplikasi bisa diuji tersembunyi di tray, jadi halaman diperlakukan seolah sedang aktif.
await send('Emulation.setFocusEmulationEnabled', { enabled: true });
