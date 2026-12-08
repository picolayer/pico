I found the cause and wrote a fix. The fix is in PR #219. It is not merged and not deployed. Users with this problem still cannot log in.

**Problem**

Users with a "+" in their email address cannot log in. An example is ana+test@example.com. For these users, login returns 401.

**Cause**

The function `normalize_email()` in `auth/src/email.rs:42` URL-decodes the stored address. This decode step changes the "+" to a space. Thus, the user lookup does not find the user.

PR #212 added this decode step. PR #212 was a refactor of the auth module (commit `a1b2c3d`, 2026-12-04).

**Fix in PR #219**

- `normalize_email()` decodes only the query string.
- The new test `login_with_plus_address` examines this problem.
- `cargo test -p auth`: 148 tests passed and 0 tests failed.

**Effect on users**

The auth logs show 312 users with failed logins from 2026-12-04 to now. The system locked 41 of these accounts after 5 failed attempts. The fix does not unlock these 41 accounts.

**Actions for you**

1. Review PR #219.
2. Merge and deploy PR #219.
3. Tell me if I can unlock the 41 accounts with `scripts/unlock.sh` after the merge.

I will not unlock the accounts before you approve.
