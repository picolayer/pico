Login is fixed in PR #219, but it isn't merged or deployed yet, so users are still locked out until it ships.

**Cause:** Users with a `+` in their email (e.g. `ana+test@example.com`) got a 401 on login. `normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address, which turned `+` into a space, so the user lookup found no one. This came in with PR #212 (commit `a1b2c3d`, 2026-12-04), a refactor of the auth module.

**Fix:** The decoding now applies only to the query string, so stored addresses keep their `+`. I added a test, `login_with_plus_address`. `cargo test -p auth` passes: 148 passed, 0 failed.

**Still needs attention:**
- **Review:** PR #219 is open and needs your review before it merges.
- **Affected users:** The auth logs show 312 users with failed logins since 2026-12-04.
- **Locked accounts:** 41 accounts are locked after 5 failed attempts. The fix doesn't unlock them. After #219 merges, I can unlock them with `scripts/unlock.sh`. Do you want me to do that? I'll wait for your OK.
