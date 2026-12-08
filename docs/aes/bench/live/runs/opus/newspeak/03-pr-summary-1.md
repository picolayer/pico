Closes #198: Unsuccessful webhook deliveries were dropped after one attempt.

**Change**

- `webhooks/deliver.ts` now retries an unsuccessful delivery with exponential backoff: 1, 2, 4, 8 and 16 seconds, with jitter.
- After the fifth unsuccessful attempt, the delivery is written to the new table `webhook_failures`.
- Migration `0042_webhook_failures.sql` only adds the table. No backfill is needed.
- New env var `WEBHOOK_MAX_ATTEMPTS`, default `5`.

**Review**

The jitter logic in `retry.ts` is the only part with real logic. Please check it carefully.

**Test**

- 12 new tests in `deliver.test.ts`.
- `bun test`: 214 passed.

**Not in this PR**

A UI to view and resend failed deliveries is tracked in #230.
