import { defineConfig, devices } from '@playwright/test'

// End-to-end: the real daemon (scripted workers, `cargo run --example fixture`) serving the
// built UI. `bun run e2e` builds both first. Each test gets its own daemon.
export default defineConfig({
  testDir: 'e2e',
  timeout: 20_000,
  expect: { timeout: 5_000 },
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 1 : 0,
  reporter: process.env.CI ? 'github' : 'list',
  use: { trace: 'retain-on-failure' },
  projects: [
    { name: 'chromium', use: { ...devices['Desktop Chrome'] } },
    // The desktop app runs in WebKit on macOS.
    { name: 'webkit', use: { ...devices['Desktop Safari'] } },
  ],
})
