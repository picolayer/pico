I found the cause and wrote a fix. The fix is not merged or deployed yet, so login is still broken for these users.

**The problem:** Users with a + in their email could not log in. An example is ana+test@example.com. Login returned a 401 error for them.

**The cause:** The function normalize_email() in auth/src/email.rs:42 decoded the stored address as a URL. That turned the + into a space, so the user lookup found nobody. This decoding came in with PR #212 (commit a1b2c3d, on 2026-12-04). That PR was a refactor of the auth module.

**The fix:** The code now decodes only the query string. I added a test named login_with_plus_address. I ran `cargo test -p auth`: 148 tests passed and 0 failed.

**What you need to do:** Please review PR #219. It is open and waits for your review.

**The impact:** The auth logs show that 312 users had failed logins since 2026-12-04. Of these, 41 accounts are locked after 5 failed attempts. The fix does not unlock them.

**A question for you:** After PR #219 merges, may I run scripts/unlock.sh to unlock the 41 accounts? I will not run it until you say yes.
