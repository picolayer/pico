## Summary

This PR closes #198. Before this change, a failed webhook delivery was dropped after one attempt. Now the system tries again.

## Changes

- `webhooks/deliver.ts` now retries a failed delivery. The wait between tries grows each time: 1, 2, 4, 8 and 16 seconds. Each wait also gets a small random change, called jitter.
- After the 5th failure, the system writes the delivery to a new table, `webhook_failures`. The migration is `0042_webhook_failures.sql`. It only adds a table, so you do not need to backfill any data.
- New environment variable `WEBHOOK_MAX_ATTEMPTS`. The default is 5.

## Where to look

Please check the jitter logic in `retry.ts` with care. It is the only part of this PR with real logic.

## Tests

- I added 12 new tests in `deliver.test.ts`.
- `bun test` result: 214 passed.

## Not in this PR

A screen to view and resend failed deliveries is not part of this change. Issue #230 tracks that work.
