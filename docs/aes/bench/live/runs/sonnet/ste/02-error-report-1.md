I found the cause of the login problem and wrote a fix. The fix is not merged or deployed yet.

**Cause**
Login failed for users who have a + in their email address, for example ana+test@example.com. Login returned 401. The function normalize_email() in auth/src/email.rs:42 URL-decoded the stored address. This changed the + to a space, so the user lookup found no user. PR #212 (commit a1b2c3d, 2026-12-04) added the decoding in a refactor of the auth module.

**Fix**
The code now decodes only the query string. I added the test login_with_plus_address. The command `cargo test -p auth` shows 148 passed and 0 failed. The fix is in PR #219, which is open.

**Impact**
The auth logs show that 312 users had failed logins since 2026-12-04. 41 accounts are locked after 5 failed attempts. The fix does not unlock these accounts.

**What I need from you**
1. Review PR #219.
2. Tell me if I can run scripts/unlock.sh after PR #219 is merged.

The script unlocks the 41 accounts. I will not run it until you approve.
