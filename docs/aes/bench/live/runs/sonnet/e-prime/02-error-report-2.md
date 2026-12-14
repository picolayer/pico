Login failed for users with a + in their email address (for example ana+test@example.com), and I found the cause and wrote a fix. The fix awaits your review in PR #219. I have not merged or deployed it.

**Cause:** `normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address, so the + turned into a space and the user lookup matched nobody. Login returned 401 each time. The decoding arrived with PR #212 (commit a1b2c3d, 2026-12-04), a refactor of the auth module.

**Fix:** The code now decodes only the query string. I added a test, `login_with_plus_address`. `cargo test -p auth` finished with 148 passed and 0 failed.

**Impact:** The auth logs show 312 users with failed logins since 2026-12-04. Of those, 41 accounts have locked after 5 failed attempts, and the fix does not unlock them.

**Decisions for you:**
1. Please review PR #219 and merge it when you approve.
2. After the merge, I can run `scripts/unlock.sh` to unlock the 41 locked accounts. I will wait for your go-ahead before I run it.
