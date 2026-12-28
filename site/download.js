/* Tanpa skrip ini, setiap tombol tetap membuka halaman rilis terbaru. */
const agent = navigator.userAgent;
const system = /Android|iPhone|iPad/.test(agent)
  ? null
  : /Windows/.test(agent)
    ? 'windows'
    : /Mac OS/.test(agent)
      ? 'mac'
      : /Linux/.test(agent)
        ? 'linux'
        : null;
const items = [...document.querySelectorAll('[data-system]')];
items.find((item) => item.dataset.system === system)?.classList.add('current');

fetch('https://api.github.com/repos/revanapriyandi/meteran/releases/latest')
  .then((response) => (response.ok ? response.json() : Promise.reject(response.status)))
  .then((release) => {
    for (const item of items) {
      const file = release.assets.find((asset) => asset.name.endsWith(item.dataset.file));
      if (file) item.querySelector('a').href = file.browser_download_url;
    }
    document.querySelector('#version').textContent =
      `Version ${release.tag_name.replace(/^v/, '')}.`;
  })
  .catch(() => {});
