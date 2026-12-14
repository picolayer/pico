## Summary

This PR fixes issue #198. Webhook deliveries that failed were dropped after one attempt. Now failed deliveries are retried with backoff. Deliveries that still fail after the last attempt are saved for later review.

## Changes

- `webhooks/deliver.ts` retries failed deliveries with exponential backoff. The waits are 1, 2, 4, 8 and 16 seconds.
- Each wait has jitter. The jitter logic is in `retry.ts`. Reviewers should check this file closely. It is the only part with real logic.
- After the 5th failure, the delivery is written to the new table `webhook_failures`.
- New migration: `0042_webhook_failures.sql`. It only adds a table. No backfill is needed.
- New environment variable `WEBHOOK_MAX_ATTEMPTS`. The default is 5.
- 12 new tests in `deliver.test.ts`. Run `bun test`: 214 passed.

## Not in this PR

- A user interface to view and resend failed deliveries. This is tracked in issue #230.

## Reviewer notes

- Please check the jitter logic in `retry.ts`.
- Please check the migration `0042_webhook_failures.sql`.

Closes #198
