Login is not yet right for all users. The fix is made in code, but it is not in use.

**The cause:** Users with a + in their email (for example ana+test@example.com) got a 401 at login. normalize_email() in auth/src/email.rs:42 was decoding the stored address, so the + became a space and the user lookup got no one. This came in with PR #212 (commit a1b2c3d, 2026-12-04), a change to the auth module.

**The change:** Now only the query string is decoded. I put in a new test, login_with_plus_address. `cargo test -p auth`: 148 passed, 0 failed.

**What is needed from you:** PR #219 is open and needs you to see it. It is not put in or deployed, so the trouble goes on till then.

**Users hit:** The auth logs say 312 users have had bad logins since 2026-12-04. 41 accounts are shut out after 5 bad tries, and the fix does not open them.

**My question:** After PR #219 is in, may I use scripts/unlock.sh to open the 41 accounts? I will not do it without your OK.
