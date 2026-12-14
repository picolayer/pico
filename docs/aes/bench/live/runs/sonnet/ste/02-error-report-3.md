I found the cause and wrote a fix. The fix is not merged and not deployed.

**Problem**
Login failed for users with a + in their email address, for example ana+test@example.com. Login returned a 401 error.

**Cause**
The function normalize_email() in auth/src/email.rs:42 URL-decoded the stored address. This changed the + to a space. The user lookup then found no user.

PR #212 (commit a1b2c3d, 2026-12-04) added the decoding. That PR was a refactor of the auth module.

**Fix**
The fix decodes only the query string. I added the new test login_with_plus_address. The command `cargo test -p auth` showed 148 passed and 0 failed.

The fix is in PR #219. The PR is open.

**Locked accounts**
The auth logs show that 312 users had failed logins since 2026-12-04. Of these, 41 accounts are locked after 5 failed attempts. The fix does not unlock these accounts.

**Your action**
1. Review PR #219.
2. Tell me if I can run scripts/unlock.sh after PR #219 merges.

The script will unlock the 41 accounts. I will not run it until you approve.
