Closes #198. Failed webhook deliveries now retry with exponential backoff instead of being dropped after one attempt.

- `webhooks/deliver.ts` retries a failed delivery with delays of 1, 2, 4, 8 and 16 seconds, plus jitter.
- After the 5th failure, the delivery is written to the new table `webhook_failures`.
- The new environment variable `WEBHOOK_MAX_ATTEMPTS` sets the attempt limit. Its default is 5.

Please review the jitter logic in `retry.ts` first. It is the only part of this change with real logic.

The migration `0042_webhook_failures.sql` only adds the table. It does not change existing data, so no backfill is needed.

I added 12 tests in `deliver.test.ts`. `bun test` reports 214 passed.

Not in this PR: a UI to view and resend failed deliveries. That work is tracked in #230.
