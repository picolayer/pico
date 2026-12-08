I found the cause of the login problem and wrote a correction. The correction is in PR #219. It is not merged or deployed.

**Problem**
Users with a "+" in their email address cannot log in. For example, ana+test@example.com gets a 401 response.

**Cause**
The function `normalize_email()` in `auth/src/email.rs:42` URL-decodes the stored address. This changes the "+" to a space, so the user lookup finds no user. PR #212 (commit `a1b2c3d`, 2026-12-04) added this step. That PR was a refactor of the auth module.

**Correction**
- `normalize_email()` now decodes only the query string.
- A new test, `login_with_plus_address`, examines this case.
- `cargo test -p auth`: 148 passed, 0 failed.

**Effect on users**
The auth logs show 312 users with failed logins since 2026-12-04. Of these, 41 accounts are locked after 5 failed attempts. The correction does not unlock these 41 accounts.

**Necessary actions**
1. Review PR #219.
2. Merge PR #219 if you approve it.
3. Tell me if I can unlock the 41 accounts with `scripts/unlock.sh` after the merge.

I will not run the script until you give approval.
