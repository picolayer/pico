## Webhook deliveries: more attempts after an error

Closes #198. Before this change, if a webhook delivery had an error, it was gone after one attempt.

### What this pull request does

- `webhooks/deliver.ts` now makes another attempt when a delivery has an error. The space of time before each new attempt goes up: 1, 2, 4, 8 and 16 seconds (exponential backoff), with jitter.
- The jitter is in `retry.ts`. **This is the only part with any hard reasoning in it, so please give it the most attention.**
- After the 5th error, the delivery is put into a new table, `webhook_failures`.
- The migration `0042_webhook_failures.sql` only puts in this new table. There is no old material to put into it.
- New env var `WEBHOOK_MAX_ATTEMPTS`. The normal value is `5`.

### Tests

- 12 new tests in `deliver.test.ts`.
- `bun test`: 214 passed.

### Not in this pull request

- A UI for seeing and sending again the deliveries that had errors. This is issue #230.
