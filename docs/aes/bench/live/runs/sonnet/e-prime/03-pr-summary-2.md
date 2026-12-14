## Retry failed webhook deliveries with exponential backoff

Closes #198. Failed webhook deliveries previously dropped after a single attempt. This PR retries them and records the ones that still fail.

### What changed

- `webhooks/deliver.ts` now retries failed deliveries with exponential backoff: 1, 2, 4, 8 and 16 seconds, each with jitter.
- After the 5th failure, the delivery gets written to a new `webhook_failures` table (migration `0042_webhook_failures.sql`). The migration only adds a table, so no backfill needed.
- New env var `WEBHOOK_MAX_ATTEMPTS` sets the attempt limit. It defaults to 5.

### Where to look

The jitter logic in `retry.ts` holds the only real logic in this PR. Please review it closely. The rest consists mostly of wiring.

### Testing

- Added 12 tests in `deliver.test.ts`.
- `bun test`: 214 passed.

### Not in this PR

A UI to view and resend failed deliveries. Issue #230 tracks that work.
