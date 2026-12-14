## Retry failed webhook deliveries

Closes #198. Failed webhook deliveries were dropped after one attempt. This PR adds retries.

### What changed

- `webhooks/deliver.ts` now retries failed deliveries.
- Retry delays use exponential backoff: 1, 2, 4, 8 and 16 seconds.
- Each delay adds jitter. The jitter logic is in `retry.ts`. Please review this part closely.
- After the 5th failed attempt, the delivery is saved to a new table, `webhook_failures`.
- Migration `0042_webhook_failures.sql` only adds the table. No backfill is needed.
- New environment variable: `WEBHOOK_MAX_ATTEMPTS`. Default: 5.

### Tests

- Added 12 new tests in `deliver.test.ts`.
- `bun test`: 214 passed.

### Not in this PR

- A UI to view and resend failed deliveries. This is tracked in #230.
