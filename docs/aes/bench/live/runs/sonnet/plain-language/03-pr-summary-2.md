## Summary

Closes #198.

Failed webhook deliveries used to be dropped after one attempt. Now the system retries them and records the ones that still fail.

## What changed

- `webhooks/deliver.ts` retries a failed delivery with exponential backoff. The waits are 1, 2, 4, 8 and 16 seconds, each with random jitter.
- After the 5th failure, the delivery is saved to a new table, `webhook_failures`.
- The new migration, `0042_webhook_failures.sql`, only adds that table. It needs no backfill.
- A new environment variable, `WEBHOOK_MAX_ATTEMPTS`, sets the number of attempts. The default is 5.

## Where to look

Please check the jitter logic in `retry.ts` first. It holds the only real logic in this PR.

## Testing

- I added 12 tests in `deliver.test.ts`.
- `bun test`: 214 passed.

## Not in this PR

A screen to view and resend failed deliveries. That work is tracked in #230.
