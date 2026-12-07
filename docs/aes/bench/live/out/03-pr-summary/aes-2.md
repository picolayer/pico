Failed webhook deliveries now retry with exponential backoff instead of being dropped after one attempt. Closes #198.

`webhooks/deliver.ts` retries a failed delivery after 1, 2, 4, 8 and 16 seconds, with jitter. After the 5th failure, it writes the delivery to a new table, `webhook_failures`.

Changes:

- `webhooks/deliver.ts`: retry loop with exponential backoff.
- `retry.ts`: backoff delay and jitter calculation.
- `0042_webhook_failures.sql`: migration that adds the `webhook_failures` table. It only adds a table, so no backfill is needed.
- New env var `WEBHOOK_MAX_ATTEMPTS`, default 5.

**Review focus:** the jitter logic in `retry.ts`. It is the only part with real logic. The rest is wiring.

Tests: 12 new tests in `deliver.test.ts`. `bun test` shows 214 passed.

Not in this PR: a UI to view and resend failed deliveries. Issue #230 tracks that work.
