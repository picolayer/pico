**Login fault: fixed in PR #219. Not merged, not deployed.**

Fault: users with + in email (ana+test@example.com) unlogin-able. Login gived 401. Wait, regular form: login **returned** 401.

Cause: normalize_email() at auth/src/email.rs:42 urldecoded the stored email. + became space. Userlook found nobody. PR #212 (commit a1b2c3d, 2026-12-04) brought the decode in.

Fix: decode query string only. Newtest added: login_with_plus_address. `cargo test -p auth`: 148 passed, 0 failed.

PR #219 is open. It needs your review.

Harm: 312 users had failed logins since 2026-12-04. 41 accounts are locked after 5 failed tries. PR #219 does not unlock them.

Question: after PR #219 merges, may I run scripts/unlock.sh on the 41 accounts? I wait for your OK.
