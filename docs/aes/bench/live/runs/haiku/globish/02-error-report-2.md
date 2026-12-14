Login is fixed, but the fix is not live yet. Here is what I found and what I did.

**The problem**

Users with a + in their email could not log in. The login returned 401.

Example: ana+test@example.com could not log in.

**The cause**

The function `normalize_email()` in `auth/src/email.rs`, line 42, decoded the stored email address as if it were URL text. In that decoding, + becomes a space. So the lookup searched for "ana test@example.com", found no user, and failed.

This decoding came in with PR #212 (commit a1b2c3d, 2026-12-04). That PR was a refactor of the auth module.

**The fix**

I changed the code so it decodes only the query string. Stored addresses are no longer changed. I added a test, `login_with_plus_address`.

Test result: `cargo test -p auth` gave 148 passed, 0 failed.

**What is still open**

- The fix is in PR #219. It is open and needs your review. It is not merged and not deployed.
- Since 2026-12-04, 312 users have had failed logins in the auth logs.
- 41 accounts are now locked after 5 failed attempts. The fix does not unlock them.

**What I need from you**

I can unlock the 41 accounts with `scripts/unlock.sh` after PR #219 merges. Do you want me to do that? Please reply yes or no.
