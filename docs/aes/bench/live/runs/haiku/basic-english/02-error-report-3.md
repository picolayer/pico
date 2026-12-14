I have the cause and a fix. The fix is not live yet.

**What was wrong**
Users with a plus sign (+) in their email could not log in. The system gave an error, 401. The cause was a function in `auth/src/email.rs`, line 42. It changed the stored address, so each + became a space. The lookup then could not find the user.

This came in with change a1b2c3d (PR #212) on 2026-12-04. That change was meant to make the auth module tidy.

**The fix**
The function now changes only the part of the address that needs it, the query string. I added a test, `login_with_plus_address`. Running `cargo test -p auth` gives 148 OK and 0 errors.

The fix is in PR #219. It is open and needs your review. I have not merged it or sent it out.

**Users affected**
Since 2026-12-04, 312 users have had logins that did not work. 41 of these accounts are blocked after 5 wrong tries. The fix does not free them.

**Next step**
After PR #219 is merged, I can free the 41 accounts with `scripts/unlock.sh`. Do you say yes? I will wait for your OK before I do this.
