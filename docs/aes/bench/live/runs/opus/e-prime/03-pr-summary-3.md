## Retry failed webhook deliveries with exponential backoff

Closes #198.

### Problem

Before this change, the system dropped any webhook delivery that failed on its first attempt and never tried it again.

### Changes

- `webhooks/deliver.ts` now retries failed deliveries with exponential backoff at 1, 2, 4, 8 and 16 seconds, with jitter.
- `retry.ts` holds the backoff and jitter logic.
- After the 5th failure, `deliver.ts` writes the delivery to a new `webhook_failures` table.
- Migration `0042_webhook_failures.sql` creates that table. It only adds a table and needs no backfill.
- A new env var, `WEBHOOK_MAX_ATTEMPTS`, sets the maximum number of attempts and defaults to `5`.

### Review focus

`retry.ts` contains the only real logic in this PR. Please check the jitter calculation closely.

### Testing

- 12 new tests in `deliver.test.ts`.
- `bun test`: 214 passed.

### Out of scope

This PR adds no UI to view or resend failed deliveries. Issue #230 tracks that work.
