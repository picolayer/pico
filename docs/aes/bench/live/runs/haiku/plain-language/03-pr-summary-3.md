## Retry failed webhook deliveries

Closes #198.

Failed webhook deliveries were dropped after one attempt. This PR retries them and stores the ones that still fail.

### What changed

- **Retries:** `webhooks/deliver.ts` retries a failed delivery with exponential backoff. The waits are 1, 2, 4, 8 and 16 seconds, with jitter added to each wait.
- **Failure storage:** After the 5th failed attempt, the delivery is written to a new table, `webhook_failures`. The migration is `0042_webhook_failures.sql`. It only adds the table. You do not need a backfill.
- **New setting:** `WEBHOOK_MAX_ATTEMPTS` sets the maximum number of attempts. The default is 5.

### Review focus

Please check the jitter logic in `retry.ts`. It is the only part of this PR with real logic.

### Testing

- Added 12 tests in `deliver.test.ts`.
- `bun test` passes: 214 tests.

### Not in this PR

- A UI to view and resend failed deliveries. This is tracked in #230.
