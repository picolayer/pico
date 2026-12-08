I found the cause and wrote a fix. The fix is not merged yet, so login is still broken for these users.

**What was wrong:** Users with a + in their email could not log in. An example is ana+test@example.com. Login returned a 401 error for them.

**Cause:** The function normalize_email() in auth/src/email.rs:42 decoded the stored address as a URL. This changed the + into a space. Then the user lookup found nobody. This decoding came in with PR #212 (commit a1b2c3d, 2026-12-04), a refactor of the auth module.

**Fix:** The code now decodes only the query string. I added a new test, login_with_plus_address. I ran `cargo test -p auth`: 148 passed, 0 failed.

**What you need to do:** The fix is in PR #219. It is open and needs your review. I did not merge it or deploy it.

**Users who are hurt:** The auth logs show 312 users with failed logins since 2026-12-04. Of these, 41 accounts are locked out after 5 failed attempts. The fix does not unlock them.

**My question:** After PR #219 merges, may I run scripts/unlock.sh to unlock the 41 accounts? I will not run it until you say yes.
