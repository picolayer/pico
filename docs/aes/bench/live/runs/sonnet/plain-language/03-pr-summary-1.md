## Retry failed webhook deliveries

Closes #198.

Failed webhook deliveries were dropped after one attempt. Now the system retries them, and it saves the ones that still fail.

### What changed

- `webhooks/deliver.ts` retries a failed delivery with exponential backoff. The waits are 1, 2, 4, 8 and 16 seconds, plus jitter (a small random delay).
- After the 5th failure, the system writes the delivery to a new `webhook_failures` table.
- Migration `0042_webhook_failures.sql` adds that table. It only adds a table, so you do not need to backfill data.
- New environment variable `WEBHOOK_MAX_ATTEMPTS` sets the number of attempts. The default is 5.

### Where to focus your review

Please check the jitter logic in `retry.ts`. It is the only part with real logic.

### Testing

- I added 12 tests in `deliver.test.ts`.
- `bun test`: 214 passed.

### Not in this PR

A screen to view and resend failed deliveries. We track that in #230.
