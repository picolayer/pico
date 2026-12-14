## Summary

This PR closes #198. Before this change, the system dropped a failed webhook delivery after one attempt.

Now `webhooks/deliver.ts` retries a failed delivery with exponential backoff. The delays are 1, 2, 4, 8 and 16 seconds, and each delay has jitter. After the fifth failure, the code writes the delivery to the new table `webhook_failures`.

## Changes

- `webhooks/deliver.ts` retries each failed delivery.
- `retry.ts` holds the jitter logic.
- Migration `0042_webhook_failures.sql` adds the table `webhook_failures`. The migration only adds a table, so no backfill is necessary.
- The new env var `WEBHOOK_MAX_ATTEMPTS` sets the number of attempts. The default value is 5.

## Review

Check the jitter logic in `retry.ts`. This is the only part of the PR with real logic.

## Tests

This PR adds 12 new tests in `deliver.test.ts`. The command `bun test` shows 214 tests passed.

## Not in this PR

This PR does not add a UI to view and resend failed deliveries. Issue #230 covers that work.
