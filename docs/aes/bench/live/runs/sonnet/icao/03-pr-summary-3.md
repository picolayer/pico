REVIEWERS, AUTHOR, WEBHOOK DELIVERY RETRY, CLOSES #198.

Problem: failed webhook deliveries were dropped after 1 attempt.

**Changes**

1. webhooks/deliver.ts retries failed deliveries.
2. Backoff 1, 2, 4, 8, 16 seconds, with jitter.
3. After the 5th failure, the delivery is written to the new table webhook_failures.

**Configuration and migration**

1. New env var WEBHOOK_MAX_ATTEMPTS. Default 5.
2. Migration 0042_webhook_failures.sql only adds a table.
3. No backfill required.

**Review**

REQUEST review of the jitter logic in retry.ts. It is the only part with real logic.

**Tests**

1. 12 new tests in deliver.test.ts.
2. `bun test`: 214 passed.

**Not in this PR**

A UI to view and resend failed deliveries. Tracked in #230.
