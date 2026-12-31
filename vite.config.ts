import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [react(), tailwindcss()],
  clearScreen: false,
  resolve: {
    alias: { '@': new URL('./src', import.meta.url).pathname.replace(/^\/([A-Z]:)/, '$1') },
  },
  server: { port: 1427, strictPort: true, watch: { ignored: ['**/src-tauri/**'] } },
  build: {
    target: 'chrome120',
    // CSP aplikasi menolak font berbentuk `data:`, jadi potongan sekecil apa pun tetap menjadi berkas.
    assetsInlineLimit: (file) => (file.endsWith('.woff2') ? false : undefined),
    chunkSizeWarningLimit: 800,
    rolldownOptions: { input: ['index.html', 'mascot.html', 'preview.html'] },
  },
});
