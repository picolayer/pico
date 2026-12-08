**USER, CLAUDE, LOGIN FAILURE: FIX READY FOR REVIEW**

1. CAUSE: normalize_email() in auth/src/email.rs:42 URL-decodes the stored address. + becomes space, user lookup fails, login returns 401. Added in PR #212, commit a1b2c3d, 2026-12-04.
2. FIX: decode query string only. New test login_with_plus_address. `cargo test -p auth`: 148 passed, 0 failed.
3. REQUEST review of PR #219. Status: open, not merged, not deployed.

**USER, CLAUDE, LOGIN FAILURE: USER IMPACT**

1. Since 2026-12-04: 312 users with failed logins.
2. 41 accounts locked after 5 failed attempts. PR #219 does not unlock them.
3. REQUEST approval to run scripts/unlock.sh on 41 accounts after PR #219 merges. STANDBY for your reply.
