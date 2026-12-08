## Retry failed webhook deliveries

Closes #198.

Before this change, the system dropped any webhook delivery that failed on its first attempt.

### Changes

- `webhooks/deliver.ts` now retries failed deliveries with exponential backoff (1, 2, 4, 8 and 16 seconds) plus jitter.
- `retry.ts` holds the backoff and jitter logic. **Reviewers: please check this file closely.** It contains the only real logic in this PR.
- After the 5th failure, `deliver.ts` writes the delivery to a new `webhook_failures` table.
- Migration `0042_webhook_failures.sql` creates that table. It only adds a table and requires no backfill.
- A new env var, `WEBHOOK_MAX_ATTEMPTS`, controls the attempt limit (default: `5`).

### Testing

- Added 12 tests in `deliver.test.ts`.
- `bun test`: 214 passed.

### Out of scope

- A UI to view and resend failed deliveries. Issue #230 tracks that work.
