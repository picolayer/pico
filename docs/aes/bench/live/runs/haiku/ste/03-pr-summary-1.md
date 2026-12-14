## Retry failed webhook deliveries

Closes #198.

Webhook deliveries that failed were dropped after one attempt. This pull request changes `webhooks/deliver.ts` to retry failed deliveries with exponential backoff. The retry waits 1, 2, 4, 8 and 16 seconds, with jitter added to each wait. Reviewers should check the jitter logic in `retry.ts`. It is the only part of this change with real logic.

After the last failed attempt, the delivery is written to the new table `webhook_failures`. The migration `0042_webhook_failures.sql` only adds this table. No backfill is needed.

The new environment variable `WEBHOOK_MAX_ATTEMPTS` sets the maximum number of attempts. The default value is 5.

Tests: 12 new tests in `deliver.test.ts`. `bun test` shows 214 passed.

Not in this pull request: a user interface to view and resend failed deliveries. This work is tracked in #230.
