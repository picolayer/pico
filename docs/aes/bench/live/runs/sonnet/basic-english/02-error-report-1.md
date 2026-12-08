The login trouble is found, and I have made a change that puts it right. It is not in use yet.

**What went wrong:** Users with a + in their email (for example ana+test@example.com) got a 401 when they tried to log in. The function `normalize_email()` in `auth/src/email.rs:42` was decoding the stored address as if it were part of a URL. That made the + a space, so the user lookup found no one.

**Where it came from:** PR #212 (commit a1b2c3d, 2026-12-04), a big change to the auth module.

**The change:** Now only the query string is decoded. I put in a new test, `login_with_plus_address`. The result of `cargo test -p auth` was 148 passed, 0 failed.

**What you have to do:** PR #219 is open and needs your look. It is not merged or deployed.

**What is still not right:**
- 312 users have had failed logins since 2026-12-04.
- 41 accounts are locked after 5 failed tries. The change in PR #219 does not unlock them.

I may unlock the 41 accounts with `scripts/unlock.sh` after PR #219 is merged. I will not do it until you say yes. Do you want me to go ahead?
