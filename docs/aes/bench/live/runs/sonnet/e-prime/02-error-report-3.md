Login failed for users whose email contains a + (for example ana+test@example.com). The server returned 401 for them.

**Cause:** `normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address. That turned the + into a space, so the user lookup matched nobody. The decoding arrived with PR #212 (commit a1b2c3d, 2026-12-04), a refactor of the auth module.

**Fix:** The function now decodes only the query string. I added a test, `login_with_plus_address`. `cargo test -p auth` passed 148 tests and failed none.

**Status:** PR #219 holds the change and needs your review. Nothing has merged or deployed, so affected users still cannot log in until it ships.

**Remaining damage:** Auth logs show 312 users with failed logins since 2026-12-04. Of those, 41 accounts locked after 5 failed attempts, and the fix will not unlock them. After PR #219 merges, I can run `scripts/unlock.sh` to unlock those 41 accounts. Do you want me to go ahead once it merges?
