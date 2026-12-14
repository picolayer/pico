Login failed for users whose email addresses contain a `+`, such as `ana+test@example.com`. Those logins returned 401.

**Cause:** `normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address. The decoding turned `+` into a space, so the user lookup found no matching account. PR #212 (commit `a1b2c3d`, 2026-12-04), a refactor of the auth module, introduced the decoding.

**Fix:** I changed the code to decode only the query string and added the test `login_with_plus_address`. `cargo test -p auth` passed with 148 tests passed and 0 failed.

**Status:**
- PR #219 contains the fix. It remains open and awaits your review. Nothing has merged or deployed.
- The auth logs show 312 users with failed logins since 2026-12-04.
- 41 accounts locked out after 5 failed attempts. The fix does not unlock them.

**Next step:** After PR #219 merges, I can unlock the 41 accounts with `scripts/unlock.sh`. Do you want me to run it? I will wait for your OK first.
