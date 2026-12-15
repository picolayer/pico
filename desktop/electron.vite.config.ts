import { resolve } from 'node:path'
import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'electron-vite'

export default defineConfig({
  main: {
    build: { rollupOptions: { input: resolve('src/main/index.ts') } },
  },
  preload: {
    // Sandboxed windows load their preload script as CommonJS.
    build: {
      rollupOptions: {
        input: resolve('src/preload/index.ts'),
        output: { format: 'cjs', entryFileNames: '[name].cjs' },
      },
    },
  },
  renderer: {
    root: 'src/renderer',
    plugins: [react(), tailwindcss()],
    resolve: { alias: { '@': resolve('src/renderer') } },
    build: {
      // electron-vite leaves it as written: minified, a window has under half as much to load and
      // parse. PICO_MINIFY=0 leaves it readable, for a CPU profile's function names.
      minify: process.env.PICO_MINIFY !== '0',
      rollupOptions: {
        input: Object.fromEntries(
          ['panel', 'window', 'island', 'settings'].map((page) => [page, resolve(`src/renderer/${page}.html`)]),
        ),
      },
    },
  },
})
