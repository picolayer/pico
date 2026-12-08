REVIEWERS, AUTHOR, WEBHOOK DELIVERY RETRY. CLOSES #198.
Failed deliveries were dropped after 1 attempt.

CHANGES, 3 ITEMS:
1. webhooks/deliver.ts retries failed deliveries. Backoff 1, 2, 4, 8, 16 seconds, with jitter.
2. After 5th failure, delivery is written to new table webhook_failures. Migration 0042_webhook_failures.sql adds the table only. No backfill.
3. New env var WEBHOOK_MAX_ATTEMPTS. Default 5.

REQUEST REVIEW:
1. retry.ts, jitter logic. Only part with real logic.

TESTS:
1. 12 new tests in deliver.test.ts.
2. `bun test`: 214 passed.

NOT IN THIS PR:
1. UI to view and resend failed deliveries. Issue #230.
