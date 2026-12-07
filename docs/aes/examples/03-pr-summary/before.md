## Summary ✨

This PR introduces a comprehensive and robust retry mechanism for webhook deliveries, significantly improving the reliability of our webhook system. This is a crucial enhancement that addresses a key pain point and ensures seamless delivery of events to our customers.

## Background

Previously, when a webhook delivery failed, it was simply dropped after a single attempt. This meant that transient network issues or temporary downstream outages could result in lost events, which is obviously not ideal for our customers who rely on these webhooks.

## Changes Made

### Core Changes
- **Exponential backoff retries**: Implemented retry logic in `webhooks/deliver.ts` with exponential backoff (1s, 2s, 4s, 8s, 16s)
- **Jitter**: Added jitter to prevent thundering herd issues
- **Dead-letter table**: Failed deliveries are now persisted to a new `webhook_failures` table after all retries are exhausted

### Database Changes
- **New migration**: Added `0042_webhook_failures.sql` to create the `webhook_failures` table
- **No backfill required**: The migration only adds a new table

### Configuration
- **New env var**: `WEBHOOK_MAX_ATTEMPTS` (defaults to 5)

## Testing 🧪

- Added 12 new unit tests in `deliver.test.ts`
- All tests passing (`bun test`: 214 passed) ✅

## Future Work

- A dashboard UI for viewing and replaying dead letters will be addressed in a follow-up (#230)

## Notes for Reviewers

Please pay special attention to the jitter logic in `retry.ts`, as this is the most complex part of the change.

## Conclusion

Overall, these changes significantly enhance the robustness and reliability of our webhook delivery system, ensuring that our customers never miss an important event. Closes #198. 🎉
