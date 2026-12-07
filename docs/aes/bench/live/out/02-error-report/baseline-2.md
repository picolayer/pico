Fixed in **PR #219**. It still needs your review and is not merged or deployed.

**Cause:** `normalize_email()` (`auth/src/email.rs:42`) URL-decoded the stored address. That turned `+` into a space, so `ana+test@example.com` matched no user and login returned 401. The bug came in with the auth refactor in PR #212 (`a1b2c3d`, 2026-12-04).

**Fix:** decode only the query string, not the stored address. I added the test `login_with_plus_address`. `cargo test -p auth` passes: 148 passed, 0 failed.

**Impact since 2026-12-04:**
- 312 users had failed logins.
- 41 accounts are locked out after 5 failed attempts. The fix won't unlock them.

**Decision: unlock the 41 accounts?**
- **How:** run `scripts/unlock.sh` after #219 merges.
- **Pro:** the users can log in again without contacting support.
- **Con:** it also clears any lockouts in that set that came from real brute-force attempts.
- **Undo:** re-lock individual accounts.

Should I run it once #219 is merged?
