Closes #198.

Failed webhook deliveries were dropped after one attempt. They are now retried, and deliveries that still fail are recorded.

## Changes

- **Retries:** `webhooks/deliver.ts` retries a failed delivery with exponential backoff (1, 2, 4, 8, 16 s) plus jitter.
- **Failure record:** after the 5th failed attempt, the delivery is written to a new `webhook_failures` table.
- **Migration:** `0042_webhook_failures.sql` only adds the table. No backfill is needed.
- **Config:** the new env var `WEBHOOK_MAX_ATTEMPTS` sets the attempt limit (default `5`).

## Review focus

`retry.ts` holds the backoff and jitter logic. It is the only part with real logic, so please check it closely. The rest is wiring.

## Tests

- 12 new tests in `deliver.test.ts`.
- `bun test`: 214 passed.

## Not in this PR

A UI to view and resend failed deliveries is tracked in #230.
