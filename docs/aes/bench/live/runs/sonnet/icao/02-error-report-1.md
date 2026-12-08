USER, CLAUDE AGENT, LOGIN FAULT, 401 ON ADDRESSES WITH PLUS SIGN.

1. CAUSE
normalize_email(), auth/src/email.rs:42, URL-decoded the stored address.
Plus became space. User lookup found nobody.
Introduced by PR #212, commit a1b2c3d, 2026-12-04.

2. FIX
PR #219, decode query string only.
New test login_with_plus_address.
`cargo test -p auth`: 148 passed, 0 failed.
PR #219 is open. Not merged. Not deployed.
REQUEST your review.

3. LOCKED ACCOUNTS
312 users had failed logins since 2026-12-04.
41 accounts locked after 5 failed attempts. Fix does not unlock them.
REQUEST your OK to run scripts/unlock.sh on the 41 accounts after PR #219 merges.

STANDBY for your reply.
