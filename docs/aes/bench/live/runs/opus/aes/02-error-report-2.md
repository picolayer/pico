PR: #219

I fixed the login failure in PR #219, and it needs your review before it can merge. Users with a `+` in their email address (for example `ana+test@example.com`) got a 401 when they logged in.

The cause was `normalize_email()` in `auth/src/email.rs:42`. It URL-decoded the stored address, so `+` became a space and the user lookup found no match. The decoding came in with PR #212 (commit `a1b2c3d`, 2026-12-04), which refactored the auth module.

The fix decodes only the query string. I added the test `login_with_plus_address`. `cargo test -p auth` shows 148 passed and 0 failed. The fix is not merged or deployed yet.

The auth logs show 312 users with failed logins since 2026-12-04. Of those, 41 accounts are locked after 5 failed attempts, and the fix does not unlock them. I can unlock them with `scripts/unlock.sh` after PR #219 merges.

May I run `scripts/unlock.sh` on those 41 accounts after PR #219 merges?
