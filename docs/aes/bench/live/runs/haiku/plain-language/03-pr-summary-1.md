Retry failed webhook deliveries and save them after the final attempt

Closes #198.

Before this change, a webhook delivery that failed was dropped after one attempt. This PR retries failed deliveries and keeps the ones that still fail.

## What changed

- **Retries:** `webhooks/deliver.ts` retries a failed delivery with exponential backoff. The waits are 1, 2, 4, 8 and 16 seconds.
- **Jitter:** `retry.ts` adds random jitter to each wait. This part has real logic, so please check it closely.
- **Saved failures:** After the 5th failed attempt, we write the delivery to the new `webhook_failures` table.
- **Migration:** `0042_webhook_failures.sql` adds the table. It does not change existing data, so no backfill is needed.
- **New setting:** `WEBHOOK_MAX_ATTEMPTS` sets the number of attempts. The default is 5.

## Testing

- Added 12 tests in `deliver.test.ts`.
- `bun test` passes: 214 tests.

## Not in this PR

- A screen to view and resend failed deliveries. This is tracked in #230.

## Review focus

- Check the jitter logic in `retry.ts`.
- Check that the migration runs safely on an existing database.
