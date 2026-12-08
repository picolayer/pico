## Retry failed webhook deliveries

Closes #198.

### Problem

When a webhook delivery failed, we dropped it after one attempt. We did not try again, and we kept no record of the failure.

### What this PR changes

- `webhooks/deliver.ts` now retries a failed delivery.
- The wait time between attempts doubles each time: 1, 2, 4, 8 and 16 seconds. This is "exponential backoff".
- We also add a small random amount to each wait. This is "jitter". Because of jitter, many failed deliveries do not all retry at the same moment.
- The jitter logic is in `retry.ts`.
- After the 5th failure, we write the delivery to a new table, `webhook_failures`.
- A new environment variable, `WEBHOOK_MAX_ATTEMPTS`, sets the number of attempts. The default is 5.

### Migration

- New migration: `0042_webhook_failures.sql`.
- It only adds the new table. It changes no old data.
- You do not need to run a backfill.

### Tests

- 12 new tests in `deliver.test.ts`.
- `bun test`: 214 passed.

### Please review

Please look closely at `retry.ts`. It is the only part of this PR with real logic. The other changes are simple.

### Not in this PR

This PR adds no user interface to view and resend failed deliveries. Issue #230 tracks that work.
