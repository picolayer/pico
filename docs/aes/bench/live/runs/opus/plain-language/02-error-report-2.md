I found the login bug and fixed it. The fix is in PR #219, which needs your review. It is not merged or deployed yet.

## What was wrong

Users with a `+` in their email address could not log in. An example is `ana+test@example.com`. Login returned a 401 (unauthorized) error.

The cause is in `normalize_email()` in `auth/src/email.rs:42`. It URL-decoded the stored email address. That turned the `+` into a space, so the user lookup found no match.

PR #212 introduced this on 2026-12-04 (commit `a1b2c3d`). That PR refactored the auth module.

## The fix

- The code now decodes only the query string, not the stored address.
- I added a test, `login_with_plus_address`.
- `cargo test -p auth`: 148 passed, 0 failed.

## Who was affected

The auth logs show 312 users with failed logins since 2026-12-04. Of these, 41 accounts are locked after 5 failed attempts. The fix does not unlock them. Those 41 users still cannot log in after you deploy it.

## What I need from you

1. **Review PR #219.** Merge and deploy it when you are satisfied.
2. **Tell me if I may unlock the 41 accounts.** I can run `scripts/unlock.sh` after PR #219 merges. I will wait for your OK before I do.
