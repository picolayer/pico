Login failed for users with a `+` in their email (for example `ana+test@example.com`), and I found the cause and wrote a fix. The fix awaits your review in PR #219, so it does not yet run in production.

**Cause:** `normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address. That turned `+` into a space, so the user lookup matched nobody and login returned 401. The decoding arrived with PR #212 (commit a1b2c3d, 2026-12-04), the auth module refactor.

**Fix:** The code now decodes only the query string. I added a test, `login_with_plus_address`, and `cargo test -p auth` finished with 148 passed and 0 failed.

**Impact:** The auth logs show 312 users with failed logins since 2026-12-04. Of those, 41 accounts have locked after 5 failed attempts. The fix does not unlock them, so those users still cannot log in after PR #219 deploys.

**Decisions for you:**
1. Please review and merge PR #219, then deploy it. I have not merged or deployed anything.
2. After the merge, may I run `scripts/unlock.sh` to unlock the 41 accounts? I will not run it until you say yes.
