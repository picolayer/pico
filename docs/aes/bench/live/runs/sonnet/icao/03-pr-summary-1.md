**REVIEWERS, AUTHOR. PR: webhook delivery retry. CLOSES #198.**

**Change**
- webhooks/deliver.ts: failed deliveries retried with exponential backoff, 1, 2, 4, 8, 16 seconds, with jitter.
- After 5th failure, delivery written to new table webhook_failures.
- New env var WEBHOOK_MAX_ATTEMPTS. Default 5.

**Migration**
- 0042_webhook_failures.sql adds table only.
- No backfill required.

**Review focus**
- retry.ts: jitter logic. Only part with real logic. REQUEST careful check.

**Tests**
- 12 new tests in deliver.test.ts.
- `bun test`: 214 passed.

**Not in this PR**
- UI to view and resend failed deliveries. Tracked in #230.
