Closes #198: `webhooks/deliver.ts` now retries a failed webhook delivery instead of dropping it after 1 attempt.

Please review the jitter logic in `retry.ts` closely. It is the only part of this PR with real logic.

Changes:

- `webhooks/deliver.ts` retries failed deliveries with exponential backoff of 1, 2, 4, 8 and 16 seconds, plus jitter.
- After the 5th failure, the delivery is written to a new table, `webhook_failures`.
- Migration `0042_webhook_failures.sql` adds that table. It only adds a table, so no backfill is needed.
- A new environment variable, `WEBHOOK_MAX_ATTEMPTS`, sets the number of attempts. The default is 5.

I added 12 tests in `deliver.test.ts`. `bun test` shows 214 passed.

This PR does not include a UI to view and resend failed deliveries. #230 tracks that work.
