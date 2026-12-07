Login is fixed in PR #219, which needs your review; it is not merged or deployed yet.

Users with a `+` in their email, such as `ana+test@example.com`, got a 401 at login. `normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address. That turned `+` into a space, so the user lookup found nobody. The decoding came in with PR #212 (commit `a1b2c3d`, 2026-12-04), a refactor of the auth module.

The fix decodes only the query string. I added the test `login_with_plus_address`, and `cargo test -p auth` shows 148 passed and 0 failed.

The auth logs show 312 users with failed logins since 2026-12-04. Of those, 41 accounts are locked after 5 failed attempts, and the fix does not unlock them. I can run `scripts/unlock.sh` to unlock them once PR #219 merges.

Should I unlock the 41 accounts after the merge?
