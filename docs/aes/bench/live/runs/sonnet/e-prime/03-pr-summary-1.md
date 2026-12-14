## Retry failed webhook deliveries with exponential backoff

Closes #198. Failed webhook deliveries previously dropped after a single attempt. They now retry, and deliveries that exhaust their retries persist for later inspection.

### What changed

- `webhooks/deliver.ts` retries failed deliveries with exponential backoff at 1, 2, 4, 8 and 16 seconds, with jitter added to each delay.
- After the 5th failure, the delivery gets written to a new `webhook_failures` table.
- A new env var, `WEBHOOK_MAX_ATTEMPTS`, controls the attempt limit. It defaults to 5.

### Where to focus review

The jitter logic in `retry.ts` holds the only real logic in this PR. Please check it closely. The rest consists mostly of wiring.

### Migration

`0042_webhook_failures.sql` only adds a table. It needs no backfill and does not touch existing data.

### Testing

I added 12 tests in `deliver.test.ts`. `bun test` reports 214 passed.

### Not in this PR

A UI to view and resend failed deliveries. Issue #230 tracks that work.
