Failed webhook deliveries now retry with exponential backoff instead of being dropped after one attempt. Closes #198.

`webhooks/deliver.ts` retries a failed delivery after 1, 2, 4, 8 and 16 seconds, with jitter on each delay. After the last failed attempt, it writes the delivery to a new `webhook_failures` table.

Please review the jitter logic in `webhooks/retry.ts` closely. It is the only part of this PR with real logic; the rest is wiring.

Changes:

- `webhooks/deliver.ts`: retries failed deliveries using the backoff schedule from `retry.ts`.
- `webhooks/retry.ts`: computes each backoff delay and adds jitter.
- `0042_webhook_failures.sql`: adds the `webhook_failures` table. It only adds a table, so no backfill is needed.
- `WEBHOOK_MAX_ATTEMPTS`: new environment variable that sets the number of attempts. The default is 5.

Testing: `deliver.test.ts` has 12 new tests. `bun test` shows 214 passed.

Not in this PR: a UI to view and resend failed deliveries. Issue #230 tracks that work.
