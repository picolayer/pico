PR: #219

Login failed for users with a `+` in their email, and PR #219 fixes it but needs your review before it can merge. It is not merged or deployed yet.

The cause was `normalize_email()` in `auth/src/email.rs:42`. It URL-decoded the stored address, so `ana+test@example.com` became `ana test@example.com`. The user lookup then found no match and returned 401. This decoding came in with PR #212 (commit `a1b2c3d`, 2026-12-04), a refactor of the auth module.

The fix decodes only the query string and leaves the stored address unchanged. I added the test `login_with_plus_address`. `cargo test -p auth` gave 148 passed and 0 failed.

The auth logs show 312 users with failed logins since 2026-12-04. Of those, 41 accounts are locked after 5 failed attempts, and the fix does not unlock them. I can unlock them with `scripts/unlock.sh` after PR #219 merges.

Do you want me to run `scripts/unlock.sh` for the 41 locked accounts once PR #219 merges?
