## Retry failed webhook deliveries

Closes #198.

Failed webhook deliveries were dropped after one attempt. This PR retries them with exponential backoff.

### Changes

- `webhooks/deliver.ts` retries a failed delivery. The wait times are 1, 2, 4, 8 and 16 seconds, with jitter.
- `retry.ts` contains the jitter logic. Reviewers must check this part carefully, because it is the only code in this PR with real logic.
- After the last failed attempt, the delivery is written to the new table `webhook_failures`.
- Migration `0042_webhook_failures.sql` adds the table. It does not change existing data, so no backfill is needed.
- The new environment variable `WEBHOOK_MAX_ATTEMPTS` sets the maximum number of attempts. The default is 5.

### Tests

- 12 new tests in `deliver.test.ts`.
- `bun test`: 214 passed.

### Not in this PR

- A user interface to view and resend failed deliveries. This is tracked in #230.
