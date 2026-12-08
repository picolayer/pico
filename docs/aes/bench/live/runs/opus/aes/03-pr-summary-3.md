This PR makes webhook deliveries retry after a failure instead of being dropped after one attempt.

Closes #198.

`webhooks/deliver.ts` now retries a failed delivery up to 5 times with exponential backoff. The waits are 1, 2, 4, 8 and 16 seconds, with jitter added. After the 5th failure, the delivery is written to a new `webhook_failures` table.

Please review `retry.ts` closely. It holds the jitter logic, and it is the only part of this PR with real logic.

Changes:

- `webhooks/deliver.ts`: retries failed deliveries with exponential backoff.
- `retry.ts`: computes the backoff delay with jitter.
- `0042_webhook_failures.sql`: migration that adds the `webhook_failures` table. It only adds a table, so it needs no backfill.
- New env var `WEBHOOK_MAX_ATTEMPTS` sets the number of attempts. The default is 5.

Testing: I added 12 tests in `deliver.test.ts`. `bun test` shows 214 passed.

Not in this PR: a UI to view and resend failed deliveries. Issue #230 tracks that work.
