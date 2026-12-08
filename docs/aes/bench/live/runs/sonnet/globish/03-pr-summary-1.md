## Summary

This PR closes #198. Before this change, a webhook delivery that failed was dropped after one attempt. Now the system tries again.

## Changes

- `webhooks/deliver.ts` now retries failed deliveries with exponential backoff. The waits are 1, 2, 4, 8 and 16 seconds. Each wait also has jitter, a small random change in the time.
- After the 5th failure, the delivery is saved in a new table, `webhook_failures`.
- The migration is `0042_webhook_failures.sql`. It only adds a table. No backfill is needed.
- New env var `WEBHOOK_MAX_ATTEMPTS`. The default is 5.

## Where to look

Please check the jitter logic in `retry.ts` with care. It is the only part with real logic.

## Tests

- I added 12 new tests in `deliver.test.ts`.
- `bun test` result: 214 passed.

## Not in this PR

A UI to view and resend failed deliveries is not part of this work. Issue #230 tracks it.
