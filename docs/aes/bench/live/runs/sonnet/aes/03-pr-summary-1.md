Closes #198: failed webhook deliveries were dropped after one attempt. They now retry with exponential backoff.

`webhooks/deliver.ts` retries a failed delivery after 1, 2, 4, 8 and 16 seconds, with jitter added to each wait. After the 5th failure, it writes the delivery to a new table, `webhook_failures`. The retry count is set by the new env var `WEBHOOK_MAX_ATTEMPTS`, which defaults to 5.

Please review the jitter logic in `retry.ts`. It is the only part with real logic.

The migration `0042_webhook_failures.sql` only adds a table. It needs no backfill.

I added 12 tests in `deliver.test.ts`. `bun test` shows 214 passed.

This PR does not include a UI to view and resend failed deliveries. That work is tracked in #230.
