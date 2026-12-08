## Retry failed webhook deliveries with exponential backoff

Closes #198

Previously, a webhook delivery that failed was dropped after a single attempt. This PR makes `webhooks/deliver.ts` retry failed deliveries with exponential backoff (1, 2, 4, 8 and 16 seconds), with jitter added to each delay.

After the 5th failure, the delivery is written to a new `webhook_failures` table so it isn't lost.

### What to review

- **Jitter logic in `retry.ts`**: this is the only part with real logic, so it's where review attention is most useful.
- **Migration `0042_webhook_failures.sql`**: only adds a table. No backfill is needed.

### Configuration

- New env var `WEBHOOK_MAX_ATTEMPTS`, default `5`.

### Testing

- Added 12 tests in `deliver.test.ts`.
- `bun test`: 214 passed.

### Not in this PR

- A UI to view and resend failed deliveries, tracked in #230.
