## Summary

This PR fixes issue #198. Webhook deliveries that failed were dropped after one attempt. Now failed deliveries retry with backoff. After the last failed attempt, the delivery is saved for later review.

## Changes

- `webhooks/deliver.ts` now retries failed deliveries with exponential backoff. The waits are 1, 2, 4, 8 and 16 seconds. Each wait also has jitter.
- The jitter logic is in `retry.ts`. This is the only part with real logic. Reviewers should check it closely.
- After the 5th failure, the delivery is written to a new table, `webhook_failures`.
- Migration `0042_webhook_failures.sql` adds the table. It does not change existing data. No backfill is needed.
- New environment variable: `WEBHOOK_MAX_ATTEMPTS`. The default is 5.

## Tests

- Added 12 new tests in `deliver.test.ts`.
- `bun test`: 214 passed.

## Not in this PR

- A UI to view and resend failed deliveries. This is tracked in issue #230.
