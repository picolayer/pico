I found the problem and wrote a fix. The fix is in PR #219. It needs your review. I have not merged or deployed it.

**The problem**

Users with a `+` in their email address could not log in. For example: `ana+test@example.com`. Login returned 401 for these users.

**The cause**

`normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address. This changed the `+` into a space. Then the user lookup found nobody.

PR #212 added this decoding. It came in with commit `a1b2c3d` on 2026-12-04, as part of a refactor of the auth module.

**The fix**

- The code now decodes only the query string. It does not decode the stored address.
- I added a new test: `login_with_plus_address`.
- `cargo test -p auth`: 148 passed, 0 failed.

**Users who were affected**

The auth logs show 312 users with failed logins since 2026-12-04.

41 of these accounts are now locked. They each had 5 failed attempts. **The fix does not unlock these 41 accounts.** They stay locked after PR #219 merges.

**What I need from you**

1. Please review and merge PR #219.
2. After the merge, I can unlock the 41 accounts with `scripts/unlock.sh`. May I do this?
