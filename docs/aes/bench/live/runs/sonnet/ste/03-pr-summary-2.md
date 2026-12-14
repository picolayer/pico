Closes #198.

## Problem

The system dropped a webhook delivery after one failed attempt. The system did not try the delivery again.

## Changes

- `webhooks/deliver.ts` now retries a failed delivery with exponential backoff. The delays are 1, 2, 4, 8, and 16 seconds. Each delay has jitter.
- After the fifth failure, the system writes the delivery to the new table `webhook_failures`.
- Migration `0042_webhook_failures.sql` adds this table. The migration only adds a table, so it needs no backfill.
- The new environment variable `WEBHOOK_MAX_ATTEMPTS` sets the maximum number of attempts. The default value is 5.

## Review

Check the jitter logic in `retry.ts`. It is the only part of this PR with complex logic.

## Tests

This PR adds 12 new tests in `deliver.test.ts`. All 214 tests pass with `bun test`.

## Not in this PR

This PR does not add a UI to view failed deliveries and send them again. Issue #230 covers that work.
