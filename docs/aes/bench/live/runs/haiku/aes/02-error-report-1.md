PR: https://github.com/amplified-industries/auth/pull/219

Login is fixed in PR #219, but it is not merged or deployed, so users still cannot log in until it ships. Users with a `+` in their email, such as `ana+test@example.com`, got a 401 on login. The cause was `normalize_email()` in `auth/src/email.rs:42`, which URL-decoded the stored address. That turned `+` into a space, so the user lookup found no one. The decoding came in with PR #212 (https://github.com/amplified-industries/auth/pull/212, commit `a1b2c3d`, 2026-12-04), a refactor of the auth module.

The fix decodes only the query string. I added the test `login_with_plus_address`. `cargo test -p auth` passed: 148 passed, 0 failed.

Auth logs show 312 users with failed logins since 2026-12-04. Of those, 41 accounts are locked after 5 failed attempts. The fix does not unlock them. After PR #219 merges, I can unlock the 41 accounts with `scripts/unlock.sh`. Do you approve that unlock, and do you want to review PR #219 first?
