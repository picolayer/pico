Login brokeful for users with plus in email. Login gave 401. Doubleplus ungood.

Cause: normalize_email() in auth/src/email.rs:42 decodeed stored address. Plus became space. Lookup findeded nobody. Decoding came in with PR #212 (commit a1b2c3d, 2026-12-04), auth refactor.

Fix: decode only query string. New test login_with_plus_address. `cargo test -p auth`: 148 passed, 0 failed.

Fix is in PR #219. Open. Needs your review. Unmerged. Undeployed.

Users: 312 failed logins since 2026-12-04. 41 accounts locked after 5 failed tries. Fix unlocks not these accounts.

After #219 merges, I unlock 41 with scripts/unlock.sh. I want your OK first. Say yes.
