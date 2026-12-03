import { svelte } from '@sveltejs/vite-plugin-svelte'
import { svelteTesting } from '@testing-library/svelte/vite'
import { defineConfig } from 'vitest/config'

// The daemon the dev server forwards API calls to (so the page and the API share an origin).
const daemon = process.env.MONISM_URL ?? 'http://127.0.0.1:7517'

export default defineConfig({
  plugins: [svelte(), svelteTesting()],
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
    proxy: { '/v1': daemon },
  },
  build: {
    // The desktop app runs in WKWebView (macOS), WebView2 (Windows) and WebKitGTK (Linux).
    target: ['safari16', 'chrome105'],
  },
  test: {
    environment: 'jsdom',
    include: ['src/**/*.test.ts'],
    setupFiles: ['src/test/setup.ts'],
  },
})
