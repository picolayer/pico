## Summary

Closes #198.

Before this change, webhooks/deliver.ts dropped a failed webhook delivery after one attempt. Now, deliver.ts retries a failed delivery with exponential backoff and jitter.

## Changes

- deliver.ts retries a failed delivery after 1, 2, 4, 8 and 16 seconds. Each delay includes jitter.
- retry.ts contains the jitter logic.
- After the 5th failure, deliver.ts writes the delivery to the new table `webhook_failures`.
- Migration `0042_webhook_failures.sql` adds the `webhook_failures` table. The migration does not change existing data. A backfill is not necessary.
- The new environment variable `WEBHOOK_MAX_ATTEMPTS` sets the maximum number of attempts. The default value is 5.

## Review

Examine the jitter logic in retry.ts carefully. This file contains the only real logic in this PR.

## Tests

- deliver.test.ts contains 12 new tests.
- `bun test`: 214 tests passed.

## Not in this PR

This PR does not include a UI to show failed deliveries and send them again. Issue #230 is for this UI.
