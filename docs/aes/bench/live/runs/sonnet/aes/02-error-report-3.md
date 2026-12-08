PR: #219

I fixed the login failure for emails with a `+`, but the fix is not merged or deployed, so it needs your review.

The cause was `normalize_email()` in `auth/src/email.rs:42`. It URL-decoded the stored address, which turned `+` into a space, so the user lookup found nobody and login returned 401. PR #212 (commit `a1b2c3d`, 2026-12-04), a refactor of the auth module, added the decoding.

PR #219 decodes only the query string. I added the test `login_with_plus_address`, and `cargo test -p auth` shows 148 passed, 0 failed. I have not checked the fix in production because nothing is deployed.

The auth logs show 312 users with failed logins since 2026-12-04. 41 accounts are locked out after 5 failed attempts, and the fix does not unlock them.

After PR #219 merges, I can run `scripts/unlock.sh` to unlock those 41 accounts. Do you approve that?
