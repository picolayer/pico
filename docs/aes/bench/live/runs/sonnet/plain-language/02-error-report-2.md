I fixed the login bug, but the fix is not live yet. PR #219 is open and needs your review.

## What went wrong

Users with a + in their email, such as ana+test@example.com, got a 401 error at login. The function `normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address. That turned the + into a space, so the user lookup found nobody.

The decoding came in with PR #212 (commit a1b2c3d, 2026-12-04), a refactor of the auth module.

## The fix

The code now decodes only the query string. I added a test, `login_with_plus_address`. Running `cargo test -p auth` gives 148 passed and 0 failed.

## Impact

- **Affected users:** The auth logs show 312 users with failed logins since 2026-12-04.
- **Locked accounts:** 41 of those accounts are locked after 5 failed attempts. The fix does not unlock them.

## What I need from you

1. Review and merge PR #219, then deploy it.
2. Tell me if I may run `scripts/unlock.sh` to unlock the 41 accounts after the merge. I won't run it until you say yes.
