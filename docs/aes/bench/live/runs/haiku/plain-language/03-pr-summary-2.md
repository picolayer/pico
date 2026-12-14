Closes #198

## Retry failed webhook deliveries

Webhook deliveries that failed were dropped after one attempt. This PR retries them with backoff and keeps the ones that still fail.

### What changed

- **Retries:** `webhooks/deliver.ts` retries a failed delivery with exponential backoff: 1, 2, 4, 8, and 16 seconds. Each delay includes jitter.
- **Jitter:** The jitter logic lives in `retry.ts`. **Reviewers, please check this part closely.** It is the only code here with real logic.
- **Failed deliveries:** After the 5th failure, the delivery is saved to the new `webhook_failures` table.
- **Migration:** `0042_webhook_failures.sql` only adds the table. It does not change existing data, so no backfill is needed.
- **New setting:** `WEBHOOK_MAX_ATTEMPTS` sets the maximum number of attempts. The default is 5.

### Testing

- Added 12 tests in `deliver.test.ts`.
- `bun test`: 214 passed.

### Not in this PR

- A UI to view and resend failed deliveries. This is tracked in #230.
