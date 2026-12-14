TO: USER
FROM: CLAUDE AGENT
SUBJECT: LOGIN FAILURE, PLUS-SIGN ADDRESSES

1. CAUSE: normalize_email() at auth/src/email.rs:42 URL-decoded stored addresses. PLUS SIGN BECAME SPACE. User lookup failed, login returned 401. Introduced by PR #212, commit a1b2c3d, 2026-12-04.

2. FIX: PR #219 OPEN. Decodes query string only. Test login_with_plus_address added. cargo test -p auth: 148 PASSED, 0 FAILED. NOT MERGED, NOT DEPLOYED. REQUEST REVIEW of PR #219.

3. IMPACT: 312 users failed logins since 2026-12-04. 41 accounts LOCKED after 5 failed attempts. FIX DOES NOT UNLOCK THEM. REQUEST AFFIRM to unlock the 41 accounts with scripts/unlock.sh after PR #219 merges.
