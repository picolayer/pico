**REVIEWERS, FROM PR AUTHOR, WEBHOOK DELIVERY RETRY**

Closes #198. Failed webhook deliveries were dropped after 1 attempt.

**CHANGES**
- `webhooks/deliver.ts`: retries failed deliveries with exponential backoff of 1, 2, 4, 8 and 16 seconds, with jitter.
- After failure 5, writes the delivery to new table `webhook_failures` (migration `0042_webhook_failures.sql`).
- New env var `WEBHOOK_MAX_ATTEMPTS`, default 5.

**REQUEST REVIEW**
- Jitter logic in `retry.ts`. This is the only part with real logic.

**DEPLOY AND TEST**
- Migration adds the table only. No backfill required.
- 12 new tests in `deliver.test.ts`.
- `bun test`: 214 passed.

**NOT IN THIS PR**
- UI to view and resend failed deliveries. Tracked in #230.
