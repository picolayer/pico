# Login error: cause found, fix ready for your review

**What was wrong:** Users with a + in their email (example: ana+test@example.com) were not able to get in. Login gave back 401.

**Cause:** normalize_email() in auth/src/email.rs:42 did URL-decoding on the stored address. The decoding made the + into a space, so the user lookup came back with no user. This decoding came in with PR #212 (commit a1b2c3d, 2026-12-04), a refactor of the auth module.

**Fix:**
- Now only the query string goes through decoding.
- I put in a new test, login_with_plus_address.
- `cargo test -p auth`: 148 passed, 0 failed.

**PR #219 is open and is not merged or deployed.** Users still have the error till it goes out. Please take a look at PR #219 and give it your review.

**Effect on users:**
- Auth logs say 312 users had logins that did not go through since 2026-12-04.
- 41 accounts are now locked after 5 attempts with no Ok.
- The fix will not make these 41 accounts free.

**Question for you:** After PR #219 is merged, may I make use of scripts/unlock.sh to make the 41 accounts free? I will do nothing to them till you say yes.
