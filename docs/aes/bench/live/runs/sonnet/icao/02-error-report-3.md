USER, CLAUDE. Login fault, cause and fix.

1. Cause: `normalize_email()`, auth/src/email.rs:42, URL-decoded the stored address. The + became a space, so the user lookup found nobody. Login returned 401 for addresses with +.
2. Introduced by PR #212, commit a1b2c3d, 2026-12-04.
3. Fix: decode the query string only. Test `login_with_plus_address` added. `cargo test -p auth`: 148 passed, 0 failed.

USER, CLAUDE. Fix status and impact.

1. PR #219 is open. NOT merged. NOT deployed.
2. 312 users had failed logins since 2026-12-04.
3. 41 accounts are locked after 5 failed attempts. The fix does NOT unlock them.

USER, CLAUDE. Requests.

1. REQUEST review of PR #219.
2. REQUEST approval to run `scripts/unlock.sh` on the 41 accounts after PR #219 merges.
3. Script will NOT run until you approve. STANDBY for your reply.
