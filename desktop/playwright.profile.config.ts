import { defineConfig } from '@playwright/test'

// Profiles that run on screen (`bun run profile`): not part of `bun run e2e`, which never shows a window.
export default defineConfig({
  testDir: 'profile',
  testMatch: '*.ts',
  // What the profiles share, not profiles.
  testIgnore: ['trace.ts', 'report.ts', 'compare.ts', 'fixtures.ts'],
  timeout: 60_000,
  workers: 1,
  reporter: 'list',
})
