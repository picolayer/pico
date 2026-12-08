Closes #198.

**Why**
A webhook delivery that had a failure was not sent again. It was given up after the first attempt.

**What is changed**
- `webhooks/deliver.ts` now makes a new attempt after each failure, with exponential backoff of 1, 2, 4, 8 and 16 seconds, with jitter.
- After the 5th failure, the delivery is put in a new table, `webhook_failures` (migration `0042_webhook_failures.sql`). The migration only adds a table. There is no backfill to do.
- New env var `WEBHOOK_MAX_ATTEMPTS`, default 5.

**For reviewers**
The jitter logic in `retry.ts` is the only part with real logic. Please see it with care.

**Tests**
12 new tests in `deliver.test.ts`. `bun test`: 214 passed.

**Not in this PR**
A UI to see failed deliveries and send them again. That is in #230.
