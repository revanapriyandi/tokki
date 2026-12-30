/**
 * Mengubah logo di `src/assets/logos` menjadi topeng 96 kali 96 piksel untuk penggambar native di Windows:
 *   node scripts/export-logos.mjs
 */
import { spawn } from 'node:child_process';
import { mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { constants, zstdCompressSync } from 'node:zlib';

const EDGE = process.env.EDGE ?? 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe';
const FROM = 'src/assets/logos';
const TO = 'src-tauri/src/native/assets';

const names = readdirSync(FROM)
  .filter((file) => file.endsWith('.svg'))
  .map((file) => file.slice(0, -4))
  .sort();
const profile = mkdtempSync(join(tmpdir(), 'tokki-logo-'));
const browser = spawn(
  EDGE,
  ['--headless=new', '--remote-debugging-port=9445', `--user-data-dir=${profile}`, 'about:blank'],
  { stdio: 'ignore' },
);

/** Dijalankan di peramban: kepekatan setiap piksel logo, sebagai base64. */
async function mask(source) {
  const image = new Image();
  image.src = `data:image/svg+xml;base64,${source}`;
  await image.decode();
  const canvas = new OffscreenCanvas(96, 96);
  const pen = canvas.getContext('2d');
  pen.drawImage(image, 0, 0, 96, 96);
  const { data } = pen.getImageData(0, 0, 96, 96);
  let text = '';
  for (let at = 3; at < data.length; at += 4) text += String.fromCharCode(data[at]);
  return btoa(text);
}

try {
  let page;
  for (let turn = 0; turn < 60 && !page; turn++) {
    await sleep(300);
    const pages = await fetch('http://127.0.0.1:9445/json').then(
      (answer) => answer.json(),
      () => [],
    );
    page = pages.find((one) => one.type === 'page');
  }
  const socket = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((resolve) => socket.addEventListener('open', resolve, { once: true }));
  const masks = [];
  for (const [id, name] of names.entries()) {
    const svg = readFileSync(join(FROM, `${name}.svg`), 'utf8').replaceAll('1em', '96');
    const expression = `(${mask})('${Buffer.from(svg).toString('base64')}')`;
    const answer = new Promise((resolve) =>
      socket.addEventListener('message', ({ data }) => resolve(JSON.parse(data)), { once: true }),
    );
    const params = { expression, awaitPromise: true, returnByValue: true };
    socket.send(JSON.stringify({ id, method: 'Runtime.evaluate', params }));
    const bytes = Buffer.from((await answer).result.result.value, 'base64');
    if (bytes.length !== 96 * 96 || !bytes.some((part) => part > 200)) {
      throw new Error(`${name} tidak tergambar`);
    }
    masks.push(bytes);
  }
  socket.close();
  const level = { params: { [constants.ZSTD_c_compressionLevel]: 19 } };
  const packed = zstdCompressSync(Buffer.concat(masks), level);
  writeFileSync(join(TO, 'logos.zst'), packed);
  writeFileSync(join(TO, 'logos.txt'), `${names.join('\n')}\n`);
  console.log(`${names.length} logo, ${Math.round(packed.length / 1024)} KB`);
} finally {
  browser.kill();
  await sleep(1000);
  rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 300 });
}
