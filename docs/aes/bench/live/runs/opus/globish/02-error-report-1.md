I found the problem and wrote a fix. The fix is in PR #219. It needs your review. It is **not merged and not deployed** yet.

**What was wrong**

Users with a `+` in their email could not log in. One example is `ana+test@example.com`. Login returned 401 for these users.

The cause is in `normalize_email()` in `auth/src/email.rs:42`. This function URL-decoded the stored address. Because of this, the `+` became a space. Then the user lookup found nobody.

This decoding came in with PR #212 (commit `a1b2c3d`, 2026-12-04). PR #212 was a refactor of the auth module.

**The fix**

- The code now decodes only the query string. It does not decode the stored address.
- I added a new test: `login_with_plus_address`.
- `cargo test -p auth`: 148 passed, 0 failed.

**Users this problem affected**

The auth logs show 312 users with failed logins since 2026-12-04.

Of these, 41 accounts are now locked. Each of them had 5 failed attempts. **The fix does not unlock these 41 accounts.** These users still cannot log in after the fix goes live.

**What I need from you**

1. Please review and merge PR #219.
2. After the merge, I can unlock the 41 accounts with `scripts/unlock.sh`. Do you want me to do this?
