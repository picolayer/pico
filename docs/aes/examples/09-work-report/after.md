PR: [acme/shop#241 Upgrade the Stripe SDK to v14](https://github.com/acme/shop/pull/241)

The shop now uses Stripe SDK 14.2.0, up from 12.18.0, and the PR is ready for your review. All 312 tests pass in [the CI run](https://github.com/acme/shop/actions/runs/8812345).

The one change with real logic is in [`payments/webhooks.ts`](https://github.com/acme/shop/pull/241/files). In v14, `constructEvent` is async, so the webhook handler now waits for it.

Related: the PR closes [issue #229](https://github.com/acme/shop/issues/229) and replaces the Dependabot [PR #240](https://github.com/acme/shop/pull/240), which you can close. Dana's [PR #238](https://github.com/acme/shop/pull/238) also changes `payments/client.ts`, so the second of the two to merge needs a rebase. An earlier attempt, [PR #236](https://github.com/acme/shop/pull/236), stopped at the same webhook change.
