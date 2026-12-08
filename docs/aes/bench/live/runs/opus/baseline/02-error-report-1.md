Found it: anyone with a `+` in their email (e.g. `ana+test@example.com`) was getting a 401 on login.

**Cause:** `normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address, so `+` became a space and the user lookup found no one. This came in with the auth refactor in PR #212 (commit `a1b2c3d`, merged 2026-12-04).

**Fix:** PR #219 now decodes only the query string, not the stored email. I added a `login_with_plus_address` test, and `cargo test -p auth` passes (148 passed, 0 failed). The PR is open and needs your review. It isn't merged or deployed yet, so users are still affected.

**Impact:** Since 2026-12-04, 312 users have had failed logins. 41 of them hit 5 failed attempts and are now locked out. The fix won't unlock them.

**Next steps:**
1. Review and merge PR #219.
2. Once it's merged, do you want me to unlock those 41 accounts with `scripts/unlock.sh`? I'll wait for your OK first.
