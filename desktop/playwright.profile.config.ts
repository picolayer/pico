import { defineConfig } from '@playwright/test'

// Profiles that run on screen (`bun run profile`): not part of `bun run e2e`, which never shows a window.
export default defineConfig({
  testDir: 'profile',
  testMatch: '*.ts',
  // What the profiles share, not a profile.
  testIgnore: 'trace.ts',
  timeout: 60_000,
  workers: 1,
  reporter: 'list',
})
