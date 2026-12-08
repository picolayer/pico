## Retry failed webhook deliveries

Closes #198.

Before this change, we dropped a webhook delivery if it failed once. Now we retry it up to 5 times. If all attempts fail, we save it so it is not lost.

### What changed

- **Retries with backoff.** `webhooks/deliver.ts` retries a failed delivery after 1, 2, 4, 8 and 16 seconds. Each wait gets a small random offset (jitter), so retries from many deliveries don't all fire at the same moment.
- **Saved failures.** After the last failed attempt, we write the delivery to a new table, `webhook_failures`.
- **New setting.** `WEBHOOK_MAX_ATTEMPTS` sets the number of attempts. The default is 5.

### Please review closely

The jitter logic in `retry.ts` is the only part with real logic. Please check it carefully. The rest of the change is wiring.

### Migration

`0042_webhook_failures.sql` only adds the new table. It needs no backfill.

### Tests

- I added 12 tests in `deliver.test.ts`.
- `bun test`: 214 passed.

### Not in this PR

A screen to view and resend failed deliveries. Issue #230 tracks that work.
