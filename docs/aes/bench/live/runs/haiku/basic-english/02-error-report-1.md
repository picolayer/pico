The login problem is put right in a change, but that change is not live yet.

**What was wrong:** Users with a + sign in their email address could not log in. The system gave them a 401 code. The reason was in the function normalize_email() in auth/src/email.rs, line 42. It turned the + sign into a space, so the system could not find the user. This came in with PR #212 on 2026-12-04, a change to the auth code.

**What I did:** I made a change so the code changes only the query string, and the email address in the database stays as it is. I also added a test, login_with_plus_address. Running `cargo test -p auth` gave 148 passed, 0 failed.

**Where it is now:** The change is in PR #219. It is open and waits for your review. It is not put in or live.

**Other points:**
- Since 2026-12-04, 312 users have had failed logins in the auth logs.
- 41 accounts cannot log in after 5 wrong tries. The fix does not open them.
- After PR #219 is put in, I may open the 41 accounts with scripts/unlock.sh. Do you say yes?
