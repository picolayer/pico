I found the problem and wrote a fix. The fix is not live yet, because it needs your review.

**What was wrong:** Users with a + in their email could not log in. An example is ana+test@example.com. Login returned a 401 error for them.

**Cause:** The function normalize_email() in auth/src/email.rs:42 decoded the stored address as a URL. That changed the + into a space. The user lookup then found nobody. This decoding came in with PR #212 (commit a1b2c3d, 2026-12-04), a refactor of the auth module.

**Fix:** The code now decodes only the query string. I added a test named login_with_plus_address. I ran `cargo test -p auth`: 148 passed, 0 failed.

**Status:** The fix is in PR #219. It is open and not merged. It is not deployed. Please review it.

**Users still affected:**
- The auth logs show 312 users had failed logins since 2026-12-04.
- 41 accounts are locked after 5 failed attempts. The fix does not unlock them.

**Your decision:** After PR #219 merges, I can unlock the 41 accounts with scripts/unlock.sh. Do you want me to run it after the merge?
