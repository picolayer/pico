Send failed webhook deliveries again

Closes #198.

What changed

Before this change, a webhook delivery that was not sent was given up after the first send. Now webhooks/deliver.ts sends again, with longer waits each time:

- Waits of 1, 2, 4, 8 and 16 seconds.
- Jitter (a small random change in each wait), so that many sends do not all come at the same time.

After the fifth send that is not sent, the delivery is put in a new table, webhook_failures, so that it may be seen later. The number of sends is set by a new env var, WEBHOOK_MAX_ATTEMPTS. Its default is 5.

Migration

0042_webhook_failures.sql only adds the table. It makes no change to old rows, so no backfill is needed.

Tests

12 new tests in deliver.test.ts. bun test: 214 passed.

Please see the jitter logic in retry.ts. It is the only part with real logic, so it needs a close look.

Not in this PR

A UI to see and send again failed deliveries. That is issue #230.
