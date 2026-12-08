Webhook deliveries now retry 5 times with backoff before they give up. Closes #198.

Before this PR, the sender dropped a failed delivery after one try. Now `webhooks/deliver.ts` retries after 1, 2, 4, 8 and 16 seconds, with jitter. After the fifth failure it writes the delivery to a new table, `webhook_failures`, so no event goes missing.

- `WEBHOOK_MAX_ATTEMPTS` sets the number of tries. The default is 5.
- Migration `0042_webhook_failures.sql` only adds the table. It needs no backfill.
- Not in this PR: a page to see and resend failed deliveries ([#230](https://github.com/acme/webhooks/issues/230)).

Tests: 12 new tests in `deliver.test.ts`. `bun test` passes 214 of 214.

For review: the jitter in `retry.ts` is the only part with real logic.
