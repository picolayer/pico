The change for the login trouble is ready in PR #219, but it is not yet merged or deployed. 41 users are still locked out and will need your OK for me to make their accounts free.

**What was wrong**
Users with a + in their email (for example ana+test@example.com) got a 401 when they made an attempt to log in. In `auth/src/email.rs:42`, `normalize_email()` did URL-decoding on the stored address. So the + was changed into a space, and the user lookup got no user. This decoding came in with PR #212 (commit `a1b2c3d`, 2026-12-04), a refactor of the auth module.

**The change**
- Decoding is now done only on the query string.
- New test: `login_with_plus_address`.
- `cargo test -p auth`: 148 passed, 0 failed.
- The change is in PR #219. It is open, and your review is the next step. It is not merged or deployed.

**Users who are still locked out**
From 2026-12-04, the auth logs have 312 users with attempts to log in that went wrong. 41 of these accounts are now locked because they had 5 wrong attempts. PR #219 does not make these accounts free again.

**Question for you**
After PR #219 is merged, I may take the lock off the 41 accounts with `scripts/unlock.sh`. Say if I may do this. I will not do it without your yes.
