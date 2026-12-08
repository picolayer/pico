Closes #198.

## The problem
A webhook delivery that failed was let go after one attempt.

## What is changed
- `webhooks/deliver.ts` now makes new attempts for a failed delivery, with exponential backoff: 1, 2, 4, 8 and 16 seconds, with jitter.
- The jitter logic is in `retry.ts`. It is the only part with real logic, so please give it a good check.
- After the 5th failure, the delivery is put in a new table, `webhook_failures` (migration `0042_webhook_failures.sql`). The migration only adds a table, so no backfill is needed.
- New env var: `WEBHOOK_MAX_ATTEMPTS`, with 5 as the default.

## Tests
- 12 new tests in `deliver.test.ts`.
- `bun test`: 214 passed.

## Not in this PR
A UI to see failed deliveries and send them again (#230).
