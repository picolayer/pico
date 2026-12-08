## Webhookfix: retry ungood deliveries

Closes #198. Before: webhook delivery unsucceeded once, then dropped. Now: delivery retries.

### Changes

- `webhooks/deliver.ts`: ungood delivery retries, waittime doubles each time: 1, 2, 4, 8, 16 seconds, plus jitter.
- `retry.ts`: jitter logic. Only part with real logic. **Reviewers: checkful here.**
- After 5th unsuccess, delivery writes to new table `webhook_failures`.
- Migration `0042_webhook_failures.sql`: adds table only. No backfill needed.
- New env var `WEBHOOK_MAX_ATTEMPTS`, default `5`.

### Tests

- 12 new tests in `deliver.test.ts`.
- `bun test`: 214 passed.

### Not in this PR

- UI to view and resend ungood deliveries: #230.
