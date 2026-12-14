Closes #198: failed webhook deliveries now retry with exponential backoff instead of being dropped after one attempt.

Retries wait 1, 2, 4, 8 and 16 seconds, with jitter. The jitter logic is in `retry.ts`. Reviewers should check it first, since it is the only part with real logic.

After the fifth failed attempt, `webhooks/deliver.ts` writes the delivery to the new `webhook_failures` table. Migration `0042_webhook_failures.sql` only adds the table, so no backfill is needed.

The maximum attempt count comes from the new environment variable `WEBHOOK_MAX_ATTEMPTS`, which defaults to 5.

I added 12 tests in `deliver.test.ts`. `bun test` passes 214 tests.

Not in this PR: a UI to view and resend failed deliveries. That work is tracked in #230.
