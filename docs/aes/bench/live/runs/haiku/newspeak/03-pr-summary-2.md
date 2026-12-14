Closes #198

Webhook deliveries that failed was dropped after one try. Now not.

Changes:
- deliver.ts retry failed deliveries. Wait grows: 1, 2, 4, 8, 16 seconds. Jitter added.
- Jitter logic in retry.ts. Reviewers check this part. It is only part with real logic.
- After 5th failure, delivery written to new table webhook_failures (0042_webhook_failures.sql). Migration only adds table. No backfill.
- New env var WEBHOOK_MAX_ATTEMPTS. Default 5.
- 12 new tests in deliver.test.ts.
- bun test: 214 passed.

Not in this PR: view and resend failed deliveries. See #230.
