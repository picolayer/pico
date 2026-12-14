## Summary

This PR closes #198. Before this change, the system dropped a webhook delivery after one failed attempt.

## Changes

- `webhooks/deliver.ts` now retries a failed delivery with exponential backoff. The wait times are 1, 2, 4, 8, and 16 seconds.
- Jitter adds a random change to each wait time.
- After the fifth failure, the code writes the delivery to a new table, `webhook_failures`.
- Migration `0042_webhook_failures.sql` adds the table. It only adds a table, so no backfill is necessary.
- The new environment variable `WEBHOOK_MAX_ATTEMPTS` sets the number of attempts. The default value is 5.

## Review

Check the jitter logic in `retry.ts`. It is the only part of this PR that has real logic.

## Tests

- This PR adds 12 new tests in `deliver.test.ts`.
- `bun test`: 214 tests passed.

## Not in this PR

This PR does not add a UI to show and resend failed deliveries. Issue #230 covers that work.
