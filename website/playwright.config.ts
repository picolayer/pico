import { defineConfig, devices } from '@playwright/test'

// The built site, served as GitHub Pages serves it, with its form posting to the waitlist's web app
// on another origin, as the live site's form posts to Google's address. The web app is the real
// Code.gs on a stand-in for Google (scripts/google.ts), with its Sheet in a file the tests read.
export const WAITLIST_FILE = '.data/e2e-waitlist.json'
const PORT = 5191
export const WAITLIST_URL = 'http://127.0.0.1:5192/exec'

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
    command: 'bun scripts/build.ts && bun scripts/serve.ts --dist',
    url: `http://localhost:${PORT}`,
    env: { PORT: String(PORT), WAITLIST_PORT: '5192', WAITLIST_URL, WAITLIST_FILE },
    reuseExistingServer: false,
  },
})
