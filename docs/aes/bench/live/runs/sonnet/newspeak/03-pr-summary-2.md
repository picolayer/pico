## Why
Closes #198. Failed webhook deliveries dropped after one try.

## What
- webhooks/deliver.ts: failed deliveries retry. Backoff is 1, 2, 4, 8, 16 seconds, with jitter.
- After 5th fail, deliver.ts writes delivery to new table webhook_failures (migration 0042_webhook_failures.sql). Migration adds table only. No backfill.
- New env var WEBHOOK_MAX_ATTEMPTS. Default 5.

## Check
retry.ts jitter logic is only real logic. Reviewers check it.

## Tests
12 new tests in deliver.test.ts. `bun test`: 214 passed.

## Not here
UI to view and resend failed deliveries. See #230.
