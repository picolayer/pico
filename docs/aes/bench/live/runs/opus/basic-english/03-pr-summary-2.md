## What this does

Closes #198. Before this change, when a webhook delivery did not go through, we let it drop after one attempt.

Now `webhooks/deliver.ts` makes another attempt when a delivery does not go through, with exponential backoff. The times between attempts are 1, 2, 4, 8 and 16 seconds, with some jitter on each.

After the 5th attempt that does not go through, the delivery is put in a new table, `webhook_failures`.

## Changes

- `webhooks/deliver.ts`: retry with exponential backoff.
- `retry.ts`: the backoff and jitter logic.
- `0042_webhook_failures.sql`: migration for the new table. It only puts in a new table, so no backfill is necessary.
- New env var `WEBHOOK_MAX_ATTEMPTS` (default: `5`).

## Tests

- 12 new tests in `deliver.test.ts`.
- `bun test`: `214 pass`.

## For reviewers

Please give the most attention to the jitter logic in `retry.ts`. It is the only part where the logic is not simple.

## Not in this PR

A UI for seeing the deliveries that did not go through, and for sending them again. That is #230.
