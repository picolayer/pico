Webhook deliveries that failed were lost after one try. This change makes them try again.

**What changes**

- When a delivery fails, `webhooks/deliver.ts` tries again. It waits 1, 2, 4, 8 and 16 seconds between tries. Each wait is also changed by a small amount, so many tries do not all happen at the same time. This logic is in `retry.ts`. Reviewers, please check this part with care.
- After the fifth failure, the delivery is kept in a new table, `webhook_failures`. The migration is `0042_webhook_failures.sql`. It only adds a table, so no old data needs to be moved.
- A new environment variable, `WEBHOOK_MAX_ATTEMPTS`, sets the number of tries. Its value is 5 if you do not set it.

**Tests**

- 12 new tests in `deliver.test.ts`.
- `bun test`: 214 passed.

**Not in this change**

- A screen to see and send again the failed deliveries. This is in issue #230.
