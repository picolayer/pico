The login bug is fixed in PR #219, which needs your review. It is not merged or deployed yet.

Users with a `+` in their email, such as `ana+test@example.com`, got a 401 on login. `normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address. That turned the `+` into a space, so the user lookup found nobody. The decoding came in with PR #212 (commit `a1b2c3d`, 2026-12-04), a refactor of the auth module.

The fix decodes only the query string. I added the test `login_with_plus_address`, and `cargo test -p auth` passed 148 tests with 0 failures.

Auth logs show 312 users with failed logins since 2026-12-04. 41 of those accounts hit the 5-attempt limit and are locked out. The fix does not unlock them. I can unlock all 41 with `scripts/unlock.sh` once PR #219 merges.

Should I run `scripts/unlock.sh` on those 41 accounts after the merge?
