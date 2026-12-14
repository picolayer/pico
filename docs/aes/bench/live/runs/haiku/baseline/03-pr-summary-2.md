## Summary

Closes #198.

Webhook deliveries that failed were dropped after a single attempt. This PR adds retries with exponential backoff and jitter, and persists deliveries that still fail after the final attempt.

## Changes

- **Retry with backoff** (`webhooks/deliver.ts`): failed deliveries are retried after 1, 2, 4, 8, and 16 seconds, with jitter applied to each delay.
- **Jitter logic** (`webhooks/retry.ts`): this is the only part of the PR with non-trivial logic, so please review it closely.
- **Dead-letter storage**: after the 5th failed attempt, the delivery is written to the new `webhook_failures` table.
- **Migration** (`0042_webhook_failures.sql`): adds the `webhook_failures` table only. No backfill is needed.
- **Configuration**: new env var `WEBHOOK_MAX_ATTEMPTS` (default `5`).

## Testing

- 12 new tests in `deliver.test.ts`.
- `bun test`: 214 passed.

## Out of scope

- A UI to view and resend failed deliveries is not included. It is tracked in #230.
