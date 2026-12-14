## Summary

Issue #198: failed webhook deliveries were not kept. Each one was tried only once.

Now a failed delivery is tried again. The wait gets longer each time: 1, 2, 4, 8 and 16 seconds. A small random change, called jitter, is put into each wait, so many failed deliveries do not all try at the same time. The jitter code is in retry.ts. Please check this part with care. It is the only part with real logic.

## Changes

- webhooks/deliver.ts: failed deliveries are tried again, with the waits above.
- After the 5th failure, the delivery is put into a new table, webhook_failures. The migration is 0042_webhook_failures.sql. It only adds the table. No data needs to be moved, so no backfill is needed.
- New setting: WEBHOOK_MAX_ATTEMPTS. The default is 5. It is the number of tries a delivery gets before it goes into webhook_failures.

## Tests

- 12 new tests in deliver.test.ts.
- bun test: 214 tests, all OK.

## Not in this change

A screen to see and send again the failed deliveries. That is issue #230.
