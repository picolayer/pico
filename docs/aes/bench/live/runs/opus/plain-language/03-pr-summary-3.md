## Retry failed webhook deliveries

Closes #198.

Before this change, a failed webhook delivery was dropped after one attempt. Now we retry it, and we save it if it keeps failing.

### What changed

- **Retries with backoff.** `webhooks/deliver.ts` now retries a failed delivery up to 5 times. The waits between attempts are 1, 2, 4, 8 and 16 seconds, with random jitter added to each wait.
- **Failed deliveries are saved.** After the 5th failure, we write the delivery to a new table, `webhook_failures`.
- **New migration.** `0042_webhook_failures.sql` adds the `webhook_failures` table. It only adds a table, so you don't need to backfill any data.
- **New setting.** The `WEBHOOK_MAX_ATTEMPTS` environment variable sets the number of attempts. The default is 5.

### Where to focus your review

Please check the jitter logic in `retry.ts`. It is the only part of this PR with real logic. The rest is wiring.

### Tests

- I added 12 tests in `deliver.test.ts`.
- `bun test`: 214 passed.

### Not in this PR

A UI to view and resend failed deliveries. Issue #230 tracks that work.
