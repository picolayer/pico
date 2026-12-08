Closes #198

Failed webhook deliveries were dropped after a single attempt. They are now retried with exponential backoff, and deliveries that still fail are recorded instead of lost.

## Changes

- **Retries with backoff** (`webhooks/deliver.ts`): failed deliveries are retried with exponential backoff (1, 2, 4, 8 and 16 seconds) plus jitter.
- **Jitter logic** (`retry.ts`): computes the backoff delay and jitter.
- **Persisting failures**: after the 5th failed attempt, the delivery is written to a new `webhook_failures` table.
- **Migration** (`0042_webhook_failures.sql`): adds the `webhook_failures` table. It only creates the table, so no backfill is needed.
- **Configuration**: new env var `WEBHOOK_MAX_ATTEMPTS`, default `5`.

## Review focus

Please look closely at `retry.ts`. It holds the only non-trivial logic in this PR.

## Testing

- Added 12 tests in `deliver.test.ts`.
- `bun test`: 214 passed.

## Not in this PR

A UI to view and resend failed deliveries is tracked in #230.
