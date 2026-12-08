## Retry failed webhook deliveries with exponential backoff

Closes #198. Previously, a webhook delivery that failed was dropped after a single attempt.

### What changed

- `webhooks/deliver.ts` now retries failed deliveries with exponential backoff of 1, 2, 4, 8, and 16 seconds, with jitter.
- After the 5th failure, the delivery is written to a new `webhook_failures` table (migration `0042_webhook_failures.sql`). The migration only adds a table, so no backfill is needed.
- New env var `WEBHOOK_MAX_ATTEMPTS`, default `5`.

### Where to look

The jitter logic in `retry.ts` is the only part with real logic, so please review it most closely.

### Testing

Added 12 tests in `deliver.test.ts`. `bun test`: 214 passed.

### Not in this PR

A UI to view and resend failed deliveries is tracked in #230.
