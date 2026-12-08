PR: #219

I fixed the login bug in PR #219, but it is open and not merged or deployed, so it needs your review.

Users with a `+` in their email, such as `ana+test@example.com`, got a 401 at login. `normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address, which turned `+` into a space. The user lookup then found nobody. PR #212 (commit `a1b2c3d`, 2026-12-04), a refactor of the auth module, added the decoding.

The fix decodes only the query string. I added the test `login_with_plus_address`. `cargo test -p auth` ran 148 tests: 148 passed, 0 failed.

The auth logs show 312 users with failed logins since 2026-12-04. 41 accounts are locked out after 5 failed attempts, and the fix does not unlock them.

I can unlock those 41 accounts with `scripts/unlock.sh` after PR #219 merges. I have not run it. Do you approve that?
