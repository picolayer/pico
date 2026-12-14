## Summary

Closes #198. Webhook deliveries that failed after one attempt dropped without a retry. This PR retries failed deliveries with exponential backoff and stores deliveries that still fail.

## Changes

- `webhooks/deliver.ts` retries failed deliveries with exponential backoff: 1, 2, 4, 8, and 16 seconds, plus jitter.
- `retry.ts` implements the jitter logic. Reviewers: this file holds the only non-trivial logic in the PR, so focus review there.
- After the fifth failed attempt, `deliver.ts` writes the delivery to the new `webhook_failures` table (`0042_webhook_failures.sql`).
- Migration 0042 only adds a table. It requires no backfill.
- The new environment variable `WEBHOOK_MAX_ATTEMPTS` sets the attempt limit. Default: 5.

## Testing

- Added 12 tests in `deliver.test.ts`.
- `bun test`: 214 passed.

## Not in this PR

- A UI to view and resend failed deliveries (#230).
