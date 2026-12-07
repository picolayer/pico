Fixed. Users with a `+` in their email (e.g. `ana+test@example.com`) couldn't log in. The fix is in **PR #219** and needs your review. It isn't merged or deployed yet.

**Cause:** `normalize_email()` (`auth/src/email.rs:42`) URL-decoded the stored address. That turned `+` into a space, so the user lookup found nobody and login returned 401. The bug came in with PR #212 (`a1b2c3d`, 2026-12-04), the auth refactor.

**Fix:** The code now decodes only the query string. I added the test `login_with_plus_address`. `cargo test -p auth` gave 148 passed, 0 failed.

**Impact since 2026-12-04:**
- 312 users had failed logins.
- 41 accounts are locked out after 5 failed attempts. The fix won't unlock them.

**Your decision: unlock the 41 accounts?**
- **How:** I'd run `scripts/unlock.sh` once PR #219 merges.
- **Pro:** Those users can log in again as soon as the fix ships, without contacting support.
- **Con:** The 41 lockouts also clear any real brute-force attempts among them. Every lockout since 12-04 matches this bug, but I haven't checked each one.
- **If we don't:** They stay locked until support clears them one by one.

Reply "unlock" and I'll run it after the merge.
