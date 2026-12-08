`webhooks/deliver.ts` now retries failed webhook deliveries with exponential backoff instead of dropping them after one attempt. Closes #198.

Retries wait 1, 2, 4, 8 and 16 seconds, with jitter. After the 5th failure, the delivery is written to a new table, `webhook_failures`. The new env var `WEBHOOK_MAX_ATTEMPTS` sets the attempt limit and defaults to 5.

Changes:
- `webhooks/deliver.ts`: retry loop with backoff.
- `retry.ts`: jitter logic.
- `0042_webhook_failures.sql`: migration that adds the `webhook_failures` table.
- `deliver.test.ts`: 12 new tests.

Please review the jitter logic in `retry.ts` first. It is the only part with real logic.

The migration only adds a table, so it needs no backfill.

`bun test` shows 214 passed.

This PR does not add a UI to view and resend failed deliveries. That work is tracked in #230.
