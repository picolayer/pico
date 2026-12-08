Closes #198. Failed webhook deliveries now retry with exponential backoff instead of being dropped after one attempt.

`webhooks/deliver.ts` retries after 1, 2, 4, 8 and 16 seconds, with jitter. The jitter logic is in `retry.ts`. It is the only part with real logic, so please check it closely.

After the 5th failure, the delivery is written to a new table, `webhook_failures`. Migration `0042_webhook_failures.sql` only adds the table, so no backfill is needed.

The new env var `WEBHOOK_MAX_ATTEMPTS` sets the attempt limit. The default is 5.

I added 12 tests in `deliver.test.ts`. `bun test` shows 214 passed.

Not in this PR: a UI to view and resend failed deliveries, tracked in #230.
