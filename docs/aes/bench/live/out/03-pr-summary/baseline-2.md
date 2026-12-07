Closes #198

Failed webhook deliveries were dropped after one attempt. They are now retried, and deliveries that still fail are recorded.

## Changes

- **Retry with backoff** (`webhooks/deliver.ts`): failed deliveries retry after 1, 2, 4, 8 and 16 seconds, with jitter.
- **Jitter logic** (`retry.ts`): this is the only part with real logic. Please review it closely.
- **Failure record**: after the 5th failed attempt, the delivery is written to a new `webhook_failures` table.
- **Migration** `0042_webhook_failures.sql`: adds the table only. No backfill needed.
- **Config**: new env var `WEBHOOK_MAX_ATTEMPTS` (default `5`).

## Tests

- 12 new tests in `deliver.test.ts`
- `bun test`: 214 passed

## Not in this PR

- UI to view and resend failed deliveries: #230
