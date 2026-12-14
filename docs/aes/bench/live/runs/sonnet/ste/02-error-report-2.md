I found the cause and made a fix. The fix is not merged or deployed yet.

**Cause**

Users with a + in their email address could not log in. One example is ana+test@example.com. Login returned a 401 error.

The function normalize_email() in auth/src/email.rs:42 URL-decoded the stored address. This changed the + to a space. The user lookup then found nobody.

PR #212 (commit a1b2c3d, 2026-12-04) added the decoding. That PR was a refactor of the auth module.

**Fix**

The code now decodes only the query string. I added the test login_with_plus_address. I ran `cargo test -p auth`. The result was 148 passed and 0 failed.

The fix is in PR #219. The PR is open. Please review it.

**Impact**

The auth logs show that 312 users had failed logins since 2026-12-04. Of these users, 41 accounts are locked after 5 failed attempts. The fix does not unlock these accounts.

**Your decision**

Do you want me to run scripts/unlock.sh after PR #219 merges? The script unlocks the 41 accounts. I will not run it until you approve.
