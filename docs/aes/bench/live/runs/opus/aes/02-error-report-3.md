PR: #219

Users with a `+` in their email address could not log in, and PR #219 fixes it. The PR is open and needs your review; it is not merged or deployed.

`normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored email address. Decoding turned `+` into a space, so `ana+test@example.com` became `ana test@example.com`. The user lookup then found no user, and login returned 401. This decoding came in with PR #212 (commit `a1b2c3d`, 2026-12-04), a refactor of the auth module.

The fix decodes only the query string, not the stored address. I added the test `login_with_plus_address`. `cargo test -p auth` passed with 148 passed and 0 failed.

The auth logs show 312 users with failed logins since 2026-12-04. 41 of those accounts are locked after 5 failed attempts, and the fix does not unlock them. After PR #219 merges, I can unlock the 41 accounts with `scripts/unlock.sh`. Do you want me to run it?
