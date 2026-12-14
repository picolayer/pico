## Summary

Closes #198. Failed webhook deliveries dropped after one attempt. This PR adds retries with exponential backoff and records deliveries that still fail after the final attempt.

## Changes

- `webhooks/deliver.ts` retries failed deliveries with exponential backoff: 1, 2, 4, 8, and 16 seconds, with jitter.
- `retry.ts` holds the jitter logic. Reviewers, please check this file closely. It contains the only non-trivial logic in this PR.
- After the 5th failure, the delivery writes to the new `webhook_failures` table. Migration `0042_webhook_failures.sql` only adds the table, so no backfill runs.
- New env var `WEBHOOK_MAX_ATTEMPTS` sets the attempt limit. Default: 5.

## Testing

- Added 12 tests in `deliver.test.ts`.
- `bun test`: 214 passed.

## Not in this PR

- A UI to view and resend failed deliveries. See #230.
