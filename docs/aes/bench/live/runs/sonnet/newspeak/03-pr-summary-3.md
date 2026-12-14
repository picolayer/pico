# Webhook retry

Closes #198: unsuccessful webhook deliveries dropped after one try.

## Changes
- webhooks/deliver.ts: failed delivery now retryed with exponential backoff: 1, 2, 4, 8, 16 seconds, with jitter.
- retry.ts: jitter logic. Only part with real logic. Reviewers check this part.
- After 5th fail, delivery written to new table webhook_failures (migration 0042_webhook_failures.sql). Migration adds table only. No backfill needful.
- New env var WEBHOOK_MAX_ATTEMPTS, default 5.

## Test
- 12 new tests in deliver.test.ts.
- `bun test`: 214 passed.

## Not in this PR
- UI to view and resend failed deliveries: issue #230.
