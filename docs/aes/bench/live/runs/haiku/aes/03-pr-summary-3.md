Closes #198. Failed webhook deliveries now retry with exponential backoff instead of being dropped after one attempt.

Each retry waits 1, 2, 4, 8 and 16 seconds, with jitter. Reviewers should check the jitter logic in `retry.ts`, because it is the only part with real logic.

After the fifth failed attempt, the delivery is written to the new table `webhook_failures`. Migration `0042_webhook_failures.sql` only adds that table, so no backfill is needed.

Changes:
- `webhooks/deliver.ts` retries failed deliveries with backoff.
- `retry.ts` computes the delay and jitter for each retry.
- New env var `WEBHOOK_MAX_ATTEMPTS` sets the attempt limit. Default: `5`.
- Migration `0042_webhook_failures.sql` adds the `webhook_failures` table.

Testing: `deliver.test.ts` has 12 new tests. `bun test` reports 214 passed.

Not in this PR: a UI to view and resend failed deliveries. That work is tracked in #230.
