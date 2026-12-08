**USER, CLAUDE, LOGIN FAULT, MESSAGE 1 OF 2**

1. Fault: users with `+` in email cannot log in, login returns 401. Example: `ana+test@example.com`.
2. Cause: `normalize_email()` in `auth/src/email.rs:42` URL-decodes stored address, `+` becomes space, user lookup finds nobody. Introduced by PR #212, commit `a1b2c3d`, 2026-12-04.
3. Fix: decode query string only. New test `login_with_plus_address`. `cargo test -p auth`: 148 passed, 0 failed.

**USER, CLAUDE, LOGIN FAULT, MESSAGE 2 OF 2**

1. Status: fix in PR #219, open. NOT merged, NOT deployed. REQUEST your review.
2. Impact: 312 users with failed logins since 2026-12-04. 41 accounts locked out after 5 failed attempts. Fix does NOT unlock them.
3. REQUEST approval to unlock 41 accounts with `scripts/unlock.sh` after PR #219 merges. STANDBY for your reply.
