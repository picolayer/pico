## What this change does

Closes #198.

Before this change, when the sending of a webhook went wrong, we made only one attempt, and the sending was gone for good.

Now `webhooks/deliver.ts` makes a new attempt after a short time, with exponential backoff: 1, 2, 4, 8 and 16 seconds, with jitter. If the 5th attempt goes wrong, we put the sending in a new table, `webhook_failures`, and so we keep a record of it.

## Changes

- **`webhooks/deliver.ts`**: makes new attempts with exponential backoff.
- **`retry.ts`**: the jitter. This is the only part where the work is not simple, so please take a good look at it.
- **`0042_webhook_failures.sql`**: a migration that only puts in a new table. No old data has to be put into it.
- **`WEBHOOK_MAX_ATTEMPTS`**: a new env var. If it is not given, it is 5.

## Tests

- 12 new tests in `deliver.test.ts`.
- `bun test`: all 214 tests come out right.

## Not in this change

- A UI for seeing the webhook sendings in `webhook_failures` and for sending them again. That work is in issue #230.
