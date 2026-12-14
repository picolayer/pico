PR: https://github.com/amplified-industries/auth/pull/219

Login is fixed in PR #219, which is open and needs your review; it is not merged or deployed. Users with a + in their email, such as ana+test@example.com, got a 401 because `normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address, turning + into a space so the lookup found no user. That decoding came in with PR #212 (commit `a1b2c3d`, 2026-12-04), a refactor of the auth module. The fix decodes only the query string and adds the test `login_with_plus_address`. `cargo test -p auth` passed 148 tests with 0 failures, which I ran locally.

Auth logs show 312 users with failed logins since 2026-12-04. Of those, 41 accounts are locked after 5 failed attempts. The fix does not unlock them. After PR #219 merges, I can unlock the 41 accounts with `scripts/unlock.sh`. Do you approve that unlock?
