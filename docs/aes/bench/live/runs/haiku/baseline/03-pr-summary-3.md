## Summary

Closes #198.

Failed webhook deliveries were dropped after a single attempt. This PR retries them with exponential backoff and, once the retry budget is exhausted, persists the failed delivery so it isn't lost.

## Changes

- **Retries (`webhooks/deliver.ts`):** Failed deliveries are retried with exponential backoff at 1s, 2s, 4s, 8s, and 16s, with jitter applied to each delay.
- **Jitter (`retry.ts`):** This is the only file with non-trivial logic. Reviewers should take a close look at the jitter calculation and confirm the delay bounds are what we intend.
- **Failure persistence:** After the 5th failed attempt, the delivery is written to a new `webhook_failures` table.
- **Migration:** `0042_webhook_failures.sql` only adds the table. No backfill is needed, since no existing deliveries are affected.
- **Configuration:** New environment variable `WEBHOOK_MAX_ATTEMPTS`, default `5`.

## Testing

- Added 12 new tests in `deliver.test.ts`.
- `bun test`: 214 passed, 0 failed.

## Out of scope

- A UI for viewing and resending failed deliveries is not included. It is tracked in #230.
