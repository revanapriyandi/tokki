/**
 * Mengekspor maskot dari Three.js untuk penggambar native di Windows. Jalankan setelah bentuk, warna, atau
 * susunan di `src/mascot/scene` berubah: node scripts/export-mascots.mjs
 * Gerak dan wajahnya tidak ikut diekspor; keduanya ditulis ulang di `src-tauri/src/native/mascot`.
 */
import { spawn } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { constants, zstdCompressSync } from 'node:zlib';

const EDGE = process.env.EDGE ?? 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe';
const PAGE = 'http://localhost:1499/scripts/export-mascots.html';
const CHUNK = 600_000;

const profile = mkdtempSync(join(tmpdir(), 'tokki-ekspor-'));
const server = spawn('node', ['node_modules/vite/bin/vite.js', '--port', '1499', '--strictPort'], {
  stdio: 'ignore',
});
const browser = spawn(
  EDGE,
  ['--headless=new', '--remote-debugging-port=9444', `--user-data-dir=${profile}`, 'about:blank'],
  { stdio: 'ignore' },
);

async function connect() {
  for (let turn = 0; turn < 60; turn++) {
    await sleep(300);
    try {
      await fetch(PAGE);
      const pages = await (await fetch('http://127.0.0.1:9444/json')).json();
      const page = pages.find((one) => one.type === 'page');
      if (page) return new WebSocket(page.webSocketDebuggerUrl);
    } catch {
      // Server atau peramban belum siap.
    }
  }
  throw new Error('peramban tidak terbuka');
}

try {
  const socket = await connect();
  await new Promise((resolve) => socket.addEventListener('open', resolve, { once: true }));
  const waiting = new Map();
  socket.addEventListener('message', ({ data }) => {
    const message = JSON.parse(data);
    waiting.get(message.id)?.(message.result);
  });
  const send = (method, params) =>
    new Promise((resolve) => {
      const id = waiting.size + 1;
      waiting.set(id, resolve);
      socket.send(JSON.stringify({ id, method, params }));
    });
  const run = async (expression) => {
    const answer = await send('Runtime.evaluate', {
      expression,
      awaitPromise: true,
      returnByValue: true,
    });
    if (answer.exceptionDetails) throw new Error(answer.exceptionDetails.exception.description);
    return answer.result.value;
  };
  await send('Page.navigate', { url: PAGE });
  for (let turn = 0; turn < 100 && !(await run('window.ready === true')); turn++) await sleep(300);
  for (const kind of ['boss', 'cool', 'cute', 'meme', 'rabbit']) {
    const about = await run(`exportMascot('${kind}')`);
    const parts = [];
    for (let from = 0; from < about.bytes; from += CHUNK) {
      parts.push(Buffer.from(await run(`part(${from}, ${CHUNK})`), 'base64'));
    }
    const small = zstdCompressSync(Buffer.concat(parts), {
      params: { [constants.ZSTD_c_compressionLevel]: 19 },
    });
    writeFileSync(`src-tauri/src/native/assets/${kind}.model.zst`, small);
    console.log(kind, about, `${Math.round(small.length / 1024)} KB`);
  }
  socket.close();
} finally {
  browser.kill();
  server.kill();
  await sleep(500);
  rmSync(profile, { recursive: true, force: true, maxRetries: 5 });
}
process.exit();
