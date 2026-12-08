Users with a `+` in their email address (for example `ana+test@example.com`) could not log in and got a 401. I have a fix ready for your review, plus one follow-up that needs your OK.

**Cause:** `normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address. Decoding turned `+` into a space, so the user lookup matched nobody. PR #212 (commit `a1b2c3d`, 2026-12-04), the auth module refactor, introduced this decoding.

**Fix:** In PR #219, the code now decodes only the query string. I added a test, `login_with_plus_address`. `cargo test -p auth` reports 148 passed, 0 failed.

**Status:** PR #219 needs your review. I have not merged or deployed it, so affected users still can't log in.

**Impact:** The auth logs show failed logins for 312 users since 2026-12-04. Of those, 41 accounts hit the lockout after 5 failed attempts. The fix won't unlock them.

**Your call:** After PR #219 merges, I can run `scripts/unlock.sh` to unlock those 41 accounts. Should I go ahead?
