## Retry failed webhook deliveries with exponential backoff

Closes #198.

### Problem

The webhook system dropped any delivery that failed on its first attempt and never tried it again.

### Changes

- `webhooks/deliver.ts` now retries failed deliveries with exponential backoff (1, 2, 4, 8, and 16 seconds) plus jitter.
- `retry.ts` holds the backoff and jitter logic.
- After the 5th failure, the delivery goes into a new `webhook_failures` table.
- Migration `0042_webhook_failures.sql` creates that table. It only adds a table, so existing data needs no backfill.
- A new env var, `WEBHOOK_MAX_ATTEMPTS` (default `5`), sets the attempt limit.

### Review focus

`retry.ts` contains the only real logic in this PR. Please check the jitter calculation closely. The other changes connect that logic to the delivery path and the new table.

### Testing

- Added 12 tests in `deliver.test.ts`.
- `bun test`: 214 passed.

### Out of scope

A UI to view and resend failed deliveries. Issue #230 tracks that work.
