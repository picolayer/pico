I found the cause and fixed it. The fix is in PR #219, which needs your review.

**Cause:** Users whose email contains a `+`, such as `ana+test@example.com`, could not log in and received a 401. `normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address, which turned `+` into a space. The user lookup then found no matching account. PR #212 (commit a1b2c3d, 2026-12-04) introduced this decoding during a refactor of the auth module.

**Fix:** The code now decodes only the query string, so stored addresses keep their `+`. I added a test, `login_with_plus_address`. `cargo test -p auth` passed: 148 passed, 0 failed.

**Current state:**
- Nobody has merged or deployed PR #219 yet, so affected users still cannot log in.
- The auth logs show 312 users with failed logins since 2026-12-04.
- The auth system locked 41 accounts after 5 failed attempts. Merging the fix does not unlock them.

**Decision needed:** After PR #219 merges, I can unlock the 41 accounts with `scripts/unlock.sh`. Do you want me to run it? I will wait for your OK before I unlock anything.
