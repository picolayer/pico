## Retry failed webhook deliveries with exponential backoff

Closes #198

### Problem
A webhook delivery that failed was dropped after a single attempt. Nothing retried it and nothing recorded it.

### Changes
- **Retries (`webhooks/deliver.ts`):** Failed deliveries are now retried with exponential backoff of 1s, 2s, 4s, 8s and 16s, plus jitter.
- **Jitter (`retry.ts`):** The backoff and jitter calculation lives here. **This is the only part with real logic, so please focus review here.**
- **Failure record (`webhook_failures`):** After the 5th failure, the delivery is written to a new `webhook_failures` table.
- **Migration `0042_webhook_failures.sql`:** Adds the new table only. No existing data is touched and no backfill is needed.
- **Config:** New env var `WEBHOOK_MAX_ATTEMPTS` controls the attempt limit. It defaults to `5`.

### Testing
- Added 12 tests in `deliver.test.ts`.
- `bun test`: 214 passed.

### Out of scope
- A UI to view and resend failed deliveries is tracked in #230.
