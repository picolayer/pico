Failed webhook deliveries now retry with exponential backoff instead of being dropped after one attempt. Closes #198.

Changes:

- `webhooks/deliver.ts` retries a failed delivery after 1, 2, 4, 8 and 16 seconds, with jitter added to each delay.
- `retry.ts` holds the backoff and jitter logic. It is the only part with real logic, so please review it closely.
- After the 5th failure, the delivery is written to a new `webhook_failures` table.
- The migration `0042_webhook_failures.sql` only adds that table. Existing data needs no backfill.
- A new env var, `WEBHOOK_MAX_ATTEMPTS`, sets the attempt limit. It defaults to 5.

Testing: `deliver.test.ts` has 12 new tests. `bun test` passed all 214 tests.

Not in this pull request: a UI to view and resend failed deliveries is tracked in #230.
