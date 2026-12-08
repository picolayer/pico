Closes #198

Failed webhook deliveries were dropped after a single attempt. They are now retried with backoff, and deliveries that keep failing are recorded instead of lost.

## Changes

- **Retries with exponential backoff** (`webhooks/deliver.ts`): failed deliveries are retried with delays of 1, 2, 4, 8 and 16 seconds, plus jitter.
- **Jitter logic** (`retry.ts`): computes the backoff delays.
- **Failure recording**: after the 5th failure, the delivery is written to a new `webhook_failures` table.
- **Migration** `0042_webhook_failures.sql`: only adds the new table. No backfill is needed.
- **New env var** `WEBHOOK_MAX_ATTEMPTS`: controls the number of attempts. It defaults to `5`.

## Review focus

`retry.ts` is the only part with real logic. Please check the backoff and jitter calculation there. The rest is mostly wiring.

## Testing

- 12 new tests in `deliver.test.ts`
- `bun test`: 214 passed

## Out of scope

A UI to view and resend failed deliveries is tracked in #230.
