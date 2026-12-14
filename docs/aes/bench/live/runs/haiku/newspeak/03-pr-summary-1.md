Fix: webhook sends that failed once were dropped. Closes issue 198.

Changes:
- webhooks/deliver.ts now tryagains failed sends. Waits grow: 1, 2, 4, 8, 16 seconds. Each wait has jitter.
- Jitter logic is in retry.ts. Reviewers: check this. It is the only part with real logic.
- After 5th fail, send is writed to new table webhook_failures. Migration: 0042_webhook_failures.sql. Migration only adds table. No backfill needed.
- New env var WEBHOOK_MAX_ATTEMPTS. Default 5.
- 12 new tests in deliver.test.ts. bun test: 214 passed.

Not in this PR:
- UI to view and resend failed sends. See issue 230.
