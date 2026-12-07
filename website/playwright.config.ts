import { defineConfig, devices } from '@playwright/test'

// The built site (`bun run e2e` builds it first), served as `bun run preview` serves it, with
// signups going to a file the tests read.
export const WAITLIST_FILE = '.data/e2e-waitlist.jsonl'
const PORT = 5191

export default defineConfig({
  testDir: 'e2e',
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  reporter: process.env.CI ? 'github' : 'list',
  use: { baseURL: `http://localhost:${PORT}` },
  projects: [
    { name: 'desktop', use: { ...devices['Desktop Chrome'], viewport: { width: 1440, height: 900 } } },
    { name: 'phone', use: { ...devices['Pixel 7'] } },
    // The iPhone's engine.
    { name: 'iphone', use: { ...devices['iPhone 15'] } },
  ],
  webServer: {
    command: 'bun scripts/serve.ts --dist',
    url: `http://localhost:${PORT}`,
    env: { PORT: String(PORT), WAITLIST_FILE },
    reuseExistingServer: false,
  },
})
