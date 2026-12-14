## Retry failed webhook deliveries with exponential backoff

Closes #198.

Failed webhook deliveries were dropped after a single attempt. This PR retries them with exponential backoff and keeps deliveries that still fail after the final attempt.

### Changes

- **`webhooks/deliver.ts`**: failed deliveries are retried with exponential backoff at 1, 2, 4, 8, and 16 seconds.
- **`webhooks/retry.ts`**: backoff calculation and jitter. This is the only file with non-trivial logic, so please review it closely.
- **`migrations/0042_webhook_failures.sql`**: adds the `webhook_failures` table. The migration only creates the table, so no backfill is needed.
- **Failure recording**: after the 5th failed attempt, the delivery is written to `webhook_failures`.
- **New env var `WEBHOOK_MAX_ATTEMPTS`**: maximum number of delivery attempts. Defaults to `5`.

### Testing

- Added 12 tests in `deliver.test.ts`.
- `bun test`: 214 passed.

### Reviewer notes

- Please check the jitter logic in `retry.ts`, in particular that the delay stays within the intended bounds for each attempt.
- Failed deliveries are stored in `webhook_failures`, but there is no UI to view or resend them yet. That is tracked in #230 and is out of scope for this PR.
