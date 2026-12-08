I found the login bug and fixed it. The fix is in PR #219, which needs your review. It is not merged or deployed yet, so users still can't log in.

## What was wrong

Users with a "+" in their email address (for example, ana+test@example.com) got a 401 error when they tried to log in.

The cause is in `normalize_email()` in `auth/src/email.rs`, line 42. The function URL-decoded the stored email address, which turned the "+" into a space. The user lookup then searched for the wrong address and found nobody.

This started with PR #212 (commit a1b2c3d, merged 2026-12-04), which refactored the auth module.

## The fix

- The code now URL-decodes only the query string, not the stored address.
- I added a test, `login_with_plus_address`.
- `cargo test -p auth` passes: 148 passed, 0 failed.

## Who is affected

The auth logs show 312 users with failed logins since 2026-12-04. Of those, 41 accounts are locked after 5 failed attempts. The fix does not unlock them, so these 41 users still can't log in after we deploy.

## What I need from you

1. **Review and merge PR #219.**
2. **Tell me whether to unlock the 41 accounts.** After PR #219 merges, I can unlock them with `scripts/unlock.sh`. I won't run it until you say yes.
