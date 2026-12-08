## Retry failed webhook deliveries

Closes #198.

Before this change, a webhook delivery that failed was dropped after one attempt. Now we retry it. If it still fails, we save it so it is not lost.

## What changed

- **Retries with backoff.** `webhooks/deliver.ts` retries a failed delivery after 1, 2, 4, 8 and 16 seconds. Each wait includes a small random offset (jitter) so retries do not all fire at once.
- **Failed deliveries are saved.** After the 5th failure, we write the delivery to a new table, `webhook_failures`.
- **New setting.** The `WEBHOOK_MAX_ATTEMPTS` environment variable sets the number of attempts. The default is 5.

## Please review closely

Please check the jitter logic in `retry.ts`. It is the only part of this PR with real logic. The rest is wiring.

## Database migration

Migration `0042_webhook_failures.sql` adds the `webhook_failures` table. It changes no existing data, so you do not need a backfill.

## Testing

- I added 12 tests in `deliver.test.ts`.
- `bun test`: 214 passed.

## Not in this PR

A page to view and resend failed deliveries. Issue #230 tracks this.
