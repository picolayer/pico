USER, CLAUDE. Login fault, cause and fix.

1. CAUSE: normalize_email(), auth/src/email.rs line 42, URL-decoded the stored address. The + became a space. User lookup found nobody. Login returned 401.
2. ORIGIN: PR #212, commit a1b2c3d, 2026-12-04.
3. FIX: decode query string only. Test login_with_plus_address added. `cargo test -p auth`: 148 passed, 0 failed.

USER, CLAUDE. Status and requests.

1. PR #219 open. Not merged. Not deployed. Since 2026-12-04, 312 users had failed logins. 41 accounts are locked after 5 failed attempts. The fix does not unlock them.
2. REQUEST review of PR #219.
3. REQUEST approval to run scripts/unlock.sh on the 41 accounts after PR #219 merges. Will not run it without your approval.

STANDBY.
