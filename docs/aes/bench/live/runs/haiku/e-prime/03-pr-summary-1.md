## Summary

Closes #198. Webhook deliveries that failed on their first attempt got dropped. This PR retries them instead.

## Changes

- `webhooks/deliver.ts` retries failed deliveries with exponential backoff: 1, 2, 4, 8, and 16 seconds, plus jitter.
- `retry.ts` computes the jitter. It holds the only non-trivial logic in this PR, so please check it closely.
- After the 5th failed attempt, `deliver.ts` writes the delivery to the new `webhook_failures` table.
- Migration `0042_webhook_failures.sql` adds the table. It does not backfill data.
- New env var `WEBHOOK_MAX_ATTEMPTS` sets the attempt limit. Default: 5.

## Testing

- Added 12 tests in `deliver.test.ts`.
- `bun test`: 214 passed.

## Not in this PR

- A UI to view and resend failed deliveries. Tracked in #230.
