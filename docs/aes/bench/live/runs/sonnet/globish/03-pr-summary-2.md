## Summary

This PR closes #198. Before this change, a failed webhook delivery was dropped after one attempt. Now the system retries it.

## Changes

- `webhooks/deliver.ts` now retries failed deliveries with exponential backoff. The waits are 1, 2, 4, 8 and 16 seconds. Each wait has jitter, which means a small random change in the time.
- After the 5th failure, the system writes the delivery to a new table, `webhook_failures`.
- The migration `0042_webhook_failures.sql` only adds this table. It needs no backfill.
- New env var `WEBHOOK_MAX_ATTEMPTS`. The default is 5.

## Where to look

Please check the jitter logic in `retry.ts` with care. It is the only part of this PR with real logic.

## Testing

- I added 12 new tests in `deliver.test.ts`.
- `bun test` result: 214 passed.

## Not in this PR

A screen to view and resend failed deliveries is not included. Issue #230 tracks that work.
