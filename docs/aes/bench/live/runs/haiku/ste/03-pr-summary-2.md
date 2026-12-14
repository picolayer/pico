## Summary

This PR fixes issue #198. Webhook deliveries that failed were dropped after one attempt. Failed deliveries are now retried with exponential backoff. After the last failed attempt, the delivery is stored for later review.

## Changes

- `webhooks/deliver.ts`: Retries failed deliveries with exponential backoff. The delays are 1, 2, 4, 8 and 16 seconds, with jitter.
- `webhooks/retry.ts`: Contains the jitter logic. Reviewers should check this file carefully. It is the only part of this PR with complex logic.
- `migrations/0042_webhook_failures.sql`: Adds the `webhook_failures` table. The migration only adds a table. No backfill is needed.
- `deliver.test.ts`: Adds 12 new tests.

## Configuration

- New environment variable: `WEBHOOK_MAX_ATTEMPTS`. The default is 5.
- After the fifth failed attempt, the delivery is written to `webhook_failures`.

## Testing

- `bun test`: 214 passed.

## Not in this PR

- A user interface to view and resend failed deliveries. This is tracked in issue #230.

## Review focus

- Check the jitter logic in `webhooks/retry.ts`.
- Check that the 5-attempt limit and the `WEBHOOK_MAX_ATTEMPTS` default match your expectations.

Closes #198.
