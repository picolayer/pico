I found the problem and wrote a fix. The fix is **not merged and not deployed yet**. It needs your review.

**What was wrong**

Users with a `+` in their email could not log in. One example is `ana+test@example.com`. Login returned 401 for these users.

The cause is in `normalize_email()` in `auth/src/email.rs:42`. This function URL-decoded the stored email address. URL decoding changes `+` into a space. Because of this, the user lookup found no user.

This decoding came in with PR #212 (commit `a1b2c3d`, 2026-12-04). That PR was a refactor of the auth module.

**The fix**

- The code now decodes only the query string. It does not decode the stored address.
- I added a new test: `login_with_plus_address`.
- `cargo test -p auth` gives 148 passed, 0 failed.
- The fix is in **PR #219**. The PR is open and needs your review.

**Users who are affected**

The auth logs show that 312 users had failed logins since 2026-12-04.

Of these, 41 accounts are now locked out. The system locked them after 5 failed attempts. **The fix does not unlock these 41 accounts.** These users still cannot log in after we deploy the fix.

**What I need from you**

1. Please review and merge PR #219.
2. After the merge, I can unlock the 41 accounts with `scripts/unlock.sh`. Do you want me to do this?
