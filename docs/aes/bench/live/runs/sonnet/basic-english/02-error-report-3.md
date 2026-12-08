Login is now put right in code, but the change is not in use yet.

**What was wrong:** Users with a + in their email (for example ana+test@example.com) were not able to log in. They got a 401. The function normalize_email() in auth/src/email.rs:42 was URL-decoding the stored address. That made the + into a space, so the user lookup got no one.

The decoding came in with PR #212 (commit a1b2c3d, 2026-12-04), a refactor of the auth module.

**The change:** Now only the query string is decoded. I put in a new test, login_with_plus_address. `cargo test -p auth` gave 148 passed, 0 failed.

**Where it is now:** The change is in PR #219. It is open and needs you to go over it. It is not merged and not deployed.

**Locked accounts:** The auth logs show 312 users with failed logins since 2026-12-04. Of these, 41 accounts are locked after 5 failed logins, and the change does not unlock them. When PR #219 is merged, I may unlock them with scripts/unlock.sh. Do you say yes to that?
