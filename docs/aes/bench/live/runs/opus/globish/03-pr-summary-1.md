## Retry failed webhook deliveries

Closes #198.

### Problem

Before this change, a webhook delivery that failed was dropped after one attempt. We did not try again, and we did not keep a record of the failure.

### What this PR changes

**1. Retries in `webhooks/deliver.ts`**

A failed delivery now tries again. The wait time doubles after each failure:

| Retry | Wait before retry |
|-------|-------------------|
| 1 | 1 second |
| 2 | 2 seconds |
| 3 | 4 seconds |
| 4 | 8 seconds |
| 5 | 16 seconds |

The code also adds jitter to each wait time. Jitter is a small random change to the wait time. It stops many failed deliveries from retrying at the same moment.

**2. New table `webhook_failures`**

After the 5th failure, the code writes the delivery to a new table, `webhook_failures`. The migration is `0042_webhook_failures.sql`.

- The migration only adds a new table.
- It does not change old data. No backfill is needed.

**3. New environment variable**

| Name | Default | Meaning |
|------|---------|---------|
| `WEBHOOK_MAX_ATTEMPTS` | `5` | The highest number of delivery attempts |

### What to review

Please check the jitter logic in `retry.ts` with care. It is the only part of this PR with real logic. The other changes are simple.

### Tests

- I added 12 new tests in `deliver.test.ts`.
- `bun test`: 214 passed.

### Not in this PR

This PR does not add a UI to view and resend failed deliveries. Issue #230 tracks that work.
