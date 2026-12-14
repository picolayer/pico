Login was doubleplusungood for users with plus in email. Plus-users could not login. Server said 401.

Cause: `normalize_email()` in auth/src/email.rs:42 decoded stored address. Plus became space. Lookup found nobody.

Bad change came in PR #212 (commit a1b2c3d, 2026-12-04), auth refactor.

Fix: decode only query string. Plus stays plus. New test `login_with_plus_address` added. `cargo test -p auth`: 148 passed, 0 failed.

Fix is in PR #219. Open. Needs your review. Not merged. Not deployed.

Bad news: 312 users had failed logins since 2026-12-04. 41 accounts locked after 5 failed tries. Fix does not unlock them.

Option: `scripts/unlock.sh` can unlock the 41 accounts after #219 merges. Want your ok first. Say yes or no.
