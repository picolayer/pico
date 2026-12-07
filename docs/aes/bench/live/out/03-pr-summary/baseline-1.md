## Retry failed webhook deliveries

Closes #198

Until now, a failed webhook delivery was dropped after a single attempt.

### Changes

- `webhooks/deliver.ts` now retries failed deliveries with exponential backoff and jitter: 1s, 2s, 4s, 8s and 16s.
- After the last failed attempt, the delivery is written to a new `webhook_failures` table.
- Migration `0042_webhook_failures.sql` only adds the new table, so no backfill is needed.
- New env var `WEBHOOK_MAX_ATTEMPTS` sets the number of attempts (default: `5`).

### Review focus

The jitter logic in `retry.ts` is the only part with real logic. Please check it carefully. The rest is wiring.

### Tests

- 12 new tests in `deliver.test.ts`
- `bun test`: 214 passed

### Out of scope

A UI to view and resend failed deliveries is tracked in #230.
