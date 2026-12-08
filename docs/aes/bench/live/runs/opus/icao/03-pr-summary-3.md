**REVIEWERS, FROM PR AUTHOR, WEBHOOK DELIVERY RETRY**

Closes #198. A failed webhook delivery was dropped after 1 attempt.

**CHANGES**
- `webhooks/deliver.ts` retries a failed delivery with exponential backoff of 1 s, 2 s, 4 s, 8 s and 16 s, plus jitter.
- After the 5th failure, the delivery goes to new table `webhook_failures`. Migration `0042_webhook_failures.sql` adds the table only. Backfill NOT REQUIRED.
- New env var `WEBHOOK_MAX_ATTEMPTS`, default 5.

**REVIEW REQUEST**
- Check the jitter logic in `retry.ts`. It is the only part with real logic.

**TESTS**
- 12 new tests in `deliver.test.ts`.
- `bun test`: 214 passed.

**NOT IN THIS PR**
- UI to view and resend failed deliveries. Tracked in #230.
