PR: #219

I fixed the login failure for emails with a + (such as `ana+test@example.com`), but PR #219 is open and needs your review. It is not merged or deployed.

Login returned 401 for these users. `normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address, so `+` became a space and the user lookup found nobody. The decoding came in with PR #212 (commit `a1b2c3d`, 2026-12-04), a refactor of the auth module.

The fix decodes only the query string. I added the test `login_with_plus_address`. `cargo test -p auth` ran 148 tests: 148 passed, 0 failed.

The auth logs show 312 users with failed logins since 2026-12-04. Of those, 41 accounts are locked out after 5 failed attempts, and the fix does not unlock them.

I can unlock the 41 accounts with `scripts/unlock.sh` after PR #219 merges. Do you want me to run it then?
