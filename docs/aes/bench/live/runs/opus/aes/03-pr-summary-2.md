This PR retries failed webhook deliveries instead of dropping them after one attempt. Closes #198.

`webhooks/deliver.ts` now retries a failed delivery with exponential backoff and jitter. The delays are 1, 2, 4, 8 and 16 seconds. After the 5th failure, it writes the delivery to a new table, `webhook_failures`.

Please review the jitter logic in `retry.ts` most closely. It is the only part with real logic; the rest is wiring.

Changes:
- `webhooks/deliver.ts`: retries with backoff, then writes to `webhook_failures` after the last failure.
- `retry.ts`: backoff delays and jitter.
- `0042_webhook_failures.sql`: adds the `webhook_failures` table. It only adds a table, so you do not need a backfill.
- New environment variable `WEBHOOK_MAX_ATTEMPTS` sets the maximum number of attempts. The default is 5.

I added 12 tests in `deliver.test.ts`. `bun test` passed 214 of 214 tests locally.

This PR does not add a UI to view and resend failed deliveries. Issue #230 tracks that work.
