## Summary

Closes #198.

Before this change, the system dropped a failed webhook delivery after one attempt. Now `webhooks/deliver.ts` retries a failed delivery with exponential backoff.

## Changes

- `webhooks/deliver.ts` retries a failed delivery after 1, 2, 4, 8 and 16 seconds.
- Each delay has jitter. The jitter logic is in `retry.ts`.
- After the fifth failure, `deliver.ts` writes the delivery to the new table `webhook_failures`.
- The migration `0042_webhook_failures.sql` adds the `webhook_failures` table.
- The migration adds only a table. It is not necessary to do a backfill.
- The new environment variable `WEBHOOK_MAX_ATTEMPTS` sets the maximum number of attempts. The default value is 5.

## Review

Examine the jitter logic in `retry.ts` carefully. This file contains the only complex logic in this pull request.

## Tests

- `deliver.test.ts` has 12 new tests.
- `bun test`: 214 tests passed.

## Not in this pull request

- A UI to show failed deliveries and send them again. Issue #230 is for this work.
