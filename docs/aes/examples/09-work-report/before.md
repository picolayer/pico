Great news! I've finished upgrading the Stripe SDK! 🎉

## What I did

I started by reading through issue #229, which tracks the upgrade, and looked at the previous attempt in PR #236, which was closed because of breaking changes in webhook signature verification. Building on that work, I upgraded the `stripe` package from 12.18.0 to 14.2.0 and updated our code to work with the new API.

## Changes

- **Package**: bumped `stripe` to 14.2.0
- **Webhooks**: `constructEvent` is now async in v14, so I updated `payments/webhooks.ts` to await it

## Things to note

- Dana's PR #238 also touches `payments/client.ts`, so there might be a merge conflict depending on which one lands first.
- The Dependabot PR #240 is now superseded by this one and can probably be closed.
- CI is green on run 8812345, with all 312 tests passing ✅

You can find all the changes in PR #241. Let me know if you'd like me to make any adjustments!
