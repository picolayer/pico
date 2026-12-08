REVIEWERS, FROM CLAUDE, WEBHOOK DELIVERY RETRY. CLOSES #198.

PROBLEM:
Failed webhook deliveries dropped after 1 attempt.

CHANGE:
- `webhooks/deliver.ts`: failed deliveries retry with exponential backoff, 1 s, 2 s, 4 s, 8 s, 16 s, with jitter.
- After 5th failure, delivery written to new table `webhook_failures`.
- New env var `WEBHOOK_MAX_ATTEMPTS`, default 5.

MIGRATION:
- `0042_webhook_failures.sql` adds 1 table only.
- No backfill required.

REQUEST REVIEW:
- `retry.ts` jitter logic. Only part with real logic. Check carefully.

TESTS:
- 12 new tests in `deliver.test.ts`.
- `bun test`: 214 passed.

NOT IN THIS PR:
- UI to view and resend failed deliveries. Tracked in #230.
