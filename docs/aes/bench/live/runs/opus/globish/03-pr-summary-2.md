## Retry failed webhook deliveries

Closes #198.

### Problem

Before this change, a webhook delivery that failed was dropped after one attempt. We did not try again. We did not keep a record of the failure.

### What this PR changes

**1. Retries with exponential backoff (`webhooks/deliver.ts`)**

When a delivery fails, we now try again. The wait time doubles after each failure:

| Attempt | Wait before attempt |
|---|---|
| 2 | 1 second |
| 3 | 2 seconds |
| 4 | 4 seconds |
| 5 | 8 seconds |
| 6 | 16 seconds |

We also add jitter. Jitter is a small random change to each wait time. It stops many retries from all running at the same moment.

**2. Record of final failures (`webhook_failures` table)**

After the 5th failure, we write the delivery to a new table, `webhook_failures`.

- Migration: `0042_webhook_failures.sql`
- The migration only adds a new table. It does not change old data. No backfill is needed.

**3. New environment variable**

- `WEBHOOK_MAX_ATTEMPTS`: the number of failures before we stop retrying. Default: `5`.

### Review notes

Please look carefully at `retry.ts`. It holds the jitter logic. This file is the only part of the PR with real logic. The other changes are simple.

### Tests

- 12 new tests in `deliver.test.ts`.
- `bun test`: 214 passed.

### Not in this PR

This PR has no user interface to view or resend failed deliveries. That work is in issue #230.
