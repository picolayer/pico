## Webhook retry

Closes #198. Failed webhook deliveries dropped after one try.

## Changes
- `webhooks/deliver.ts`: failed deliveries now retry. Backoff doubles: 1, 2, 4, 8, 16 seconds, with jitter.
- After 5th fail, delivery goes into new table `webhook_failures` (`0042_webhook_failures.sql`). Migration adds table only. No backfill.
- New env var `WEBHOOK_MAX_ATTEMPTS`. Default 5.

## Review
Check `retry.ts` plusfull. Jitter logic is only real logic.

## Tests
12 new tests in `deliver.test.ts`. `bun test`: 214 passed.

## Not in this PR
UI to view and resend failed deliveries. See #230.
