Login is fixed in PR #219, but the fix isn't merged or deployed yet, so affected users still can't log in until it ships.

**What was happening:** Users with a `+` in their email address (for example, `ana+test@example.com`) got a 401 on login. `normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address, which turned `+` into a space. The user lookup then found no account. This came in with PR #212 (commit `a1b2c3d`, 2026-12-04), a refactor of the auth module.

**The fix:** The code now decodes only the query string, so stored addresses keep their `+`. I added a test, `login_with_plus_address`. `cargo test -p auth` passes: 148 passed, 0 failed.

**Impact:** The auth logs show 312 users with failed logins since 2026-12-04. 41 of those accounts are locked after 5 failed attempts. The fix doesn't unlock them.

**What I need from you:**
1. Review and merge PR #219. I haven't merged or deployed it.
2. Approve unlocking the 41 accounts. I can run `scripts/unlock.sh` once #219 is merged. Should I go ahead?
