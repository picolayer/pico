**Closes #198.** Unsuccessful webhook deliveries were dropped after one attempt. Now no drop.

**Change:**
- `webhooks/deliver.ts` retries unsuccessful deliveries with exponential backoff: 1, 2, 4, 8, 16 seconds, plus jitter.
- After 5th unsuccess, delivery writes to new table `webhook_failures`.
- Migration `0042_webhook_failures.sql` adds table only. No backfill needed.
- New env var `WEBHOOK_MAX_ATTEMPTS`, default 5.

**Review:** `retry.ts` jitter logic. Only part with real logic. Reviewers check it.

**Tests:** 12 new tests in `deliver.test.ts`. `bun test`: 214 passed.

**Not in this PR:** UI to view and resend unsuccessful deliveries (#230).
