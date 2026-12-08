## Summary

Closes #198.

Before this change, the system discarded a failed webhook delivery after one attempt. Now `webhooks/deliver.ts` tries the delivery again with exponential backoff and jitter.

## Changes

- `webhooks/deliver.ts`: After a failure, the code tries the delivery again. The delays are 1, 2, 4, 8 and 16 seconds, with jitter.
- `retry.ts`: This file contains the jitter logic.
- After the 5th failure, the code writes the delivery to the new `webhook_failures` table.
- Migration `0042_webhook_failures.sql`: This migration adds only the `webhook_failures` table. A backfill is not necessary.
- New environment variable `WEBHOOK_MAX_ATTEMPTS`: The default value is 5.

## Review

Do a careful check of the jitter logic in `retry.ts`. This is the only part of the change that has real logic.

## Tests

- This change adds 12 new tests in `deliver.test.ts`.
- `bun test`: 214 tests passed.

## Not in this PR

This PR does not add a UI to show failed deliveries and send them again. Issue #230 contains this work.
