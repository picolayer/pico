The login bug is fixed in the code, but the fix is not live yet.

**What was wrong**

Users with a plus sign (+) in their email could not log in. The login returned error 401.

The cause is in `auth/src/email.rs`, line 42. The function `normalize_email()` decoded the email address, so the plus sign became a space. The user search then found no user.

This change came in with commit `a1b2c3d` on 2026-12-04, in pull request #212.

**The fix**

The code now decodes only the query string. The email address stays as it is.

I added a new test, `login_with_plus_address`.

`cargo test -p auth`: 148 passed, 0 failed.

**Current status**

The fix is in pull request #219. It is open. It is not merged into the main code. It is not on the live server yet.

Please review #219. After you merge it, the fix goes live.

**Affected users**

The logs show that 312 users had failed logins since 2026-12-04.

41 accounts are now locked after 5 failed attempts. The fix does not unlock them.

I can unlock these 41 accounts with `scripts/unlock.sh`. I will do this only after #219 merges. Would you like me to unlock them then? Please answer yes or no.
