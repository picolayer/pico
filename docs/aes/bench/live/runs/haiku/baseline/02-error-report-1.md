Login is fixed in PR #219, but it needs your review before it can ship. Nothing is merged or deployed yet.

**Cause:** Users with a `+` in their email (like `ana+test@example.com`) got a 401 on login. `normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address, which turned `+` into a space, so the user lookup found no one. The decoding was introduced in PR #212 (commit `a1b2c3d`, 2026-12-04), a refactor of the auth module.

**Fix:** The code now decodes only the query string, so stored addresses keep their `+`. I added a test, `login_with_plus_address`. `cargo test -p auth` passes (148 passed, 0 failed).

**Affected users:** The auth logs show 312 users with failed logins since 2026-12-04. Of those, 41 accounts are locked after 5 failed attempts. The fix doesn't unlock them, so they'll stay locked after deploy unless we act.

**Next steps:**
1. Review and merge PR #219.
2. Once it's merged, I can run `scripts/unlock.sh` to unlock the 41 accounts. Do you want me to go ahead with that? I'll wait for your OK before running it.
