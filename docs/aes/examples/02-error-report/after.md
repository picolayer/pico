PR: [acme/auth#219 Fix login for emails with a plus sign](https://github.com/acme/auth/pull/219)

Users with a `+` in their email, like `ana+test@example.com`, could not log in. The fix is in PR #219 and needs your review.

Cause: `normalize_email()` in [`auth/src/email.rs:42`](https://github.com/acme/auth/blob/a1b2c3d/auth/src/email.rs#L42) URL-decoded the stored address. The `+` became a space, so the user lookup found nobody and login returned 401. [PR #212](https://github.com/acme/auth/pull/212) (commit [`a1b2c3d`](https://github.com/acme/auth/commit/a1b2c3d), 2026-12-04) added the decoding.

Fix: decode only the query string. I added the test `login_with_plus_address`; `cargo test -p auth` passes 148 of 148.

Impact, from the auth logs: 312 users failed to log in since 2026-12-04. 41 of them hit the lockout after 5 failures, and the fix does not unlock them.

Should I unlock the 41 accounts with `scripts/unlock.sh` after PR #219 merges?
