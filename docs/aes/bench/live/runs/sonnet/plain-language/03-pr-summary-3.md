## Retry failed webhook deliveries

Closes #198.

Failed webhook deliveries used to be dropped after one attempt. Now the system retries them and records the ones that still fail.

### What changed

- `webhooks/deliver.ts` retries a failed delivery with exponential backoff. The waits are 1, 2, 4, 8 and 16 seconds, with jitter added to each.
- After the 5th failure, the delivery is saved to a new table, `webhook_failures`.
- The new environment variable `WEBHOOK_MAX_ATTEMPTS` sets the number of attempts. The default is 5.

### Where to look

Please check the jitter logic in `retry.ts`. It is the only part with real logic.

### Migration

`0042_webhook_failures.sql` adds the `webhook_failures` table. It changes nothing else, and it needs no backfill.

### Testing

- I added 12 tests in `deliver.test.ts`.
- `bun test`: 214 passed.

### Not in this PR

A screen to view and resend failed deliveries. Issue #230 tracks that work.
