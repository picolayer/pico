## Summary

Closes #198. Failed webhook deliveries previously dropped after one attempt. `webhooks/deliver.ts` now retries them with exponential backoff and jitter, and records deliveries that exhaust their retries.

## Changes

- **Retries:** `webhooks/deliver.ts` retries a failed delivery after 1, 2, 4, 8 and 16 seconds, with jitter added to each delay.
- **Failure record:** After the 5th failure, the delivery goes into a new `webhook_failures` table (migration `0042_webhook_failures.sql`). The migration only adds a table, so no backfill needed.
- **Configuration:** New env var `WEBHOOK_MAX_ATTEMPTS`, default `5`.

## Where to look

The jitter logic in `retry.ts` holds the only real logic in this PR. Please review it most closely. The rest consists of wiring around it.

## Testing

- Added 12 tests in `deliver.test.ts`.
- `bun test`: 214 passed.

## Not in this PR

A UI to view and resend failed deliveries. Issue #230 tracks that work.
