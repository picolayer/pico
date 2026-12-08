Login fails for anyone with a `+` in their email address (e.g. `ana+test@example.com`); they get a 401. The fix is ready in PR #219 and needs your review. It isn't merged or deployed yet.

**Cause:** `normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address, so `+` became a space and the user lookup found nobody. The decoding came in with PR #212 (commit `a1b2c3d`, 2026-12-04), the auth module refactor.

**Fix:** Only the query string is decoded now. I added a test, `login_with_plus_address`. `cargo test -p auth` passes: 148 passed, 0 failed.

**Impact so far:** Since 2026-12-04, 312 users have had failed logins. 41 of them are locked out after 5 failed attempts, and the fix won't unlock them.

**Decision needed:** After #219 merges, should I unlock those 41 accounts with `scripts/unlock.sh`? I'll wait for your OK first.
