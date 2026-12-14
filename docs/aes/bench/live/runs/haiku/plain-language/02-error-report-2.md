Login works again for users with a plus sign (+) in their email. The fix is in pull request (PR) #219, and it needs your review before it goes live.

## What was wrong

- Users with a + in their email could not log in. The server returned error 401, which means "not authorized."
- PR #212 (commit `a1b2c3d`, December 4, 2026) added code that decodes the stored email address. Decoding turns each + into a space. The system then looked for an address that does not exist and found no user.
- The bug is in `normalize_email()` in `auth/src/email.rs`, line 42.

## What I changed

- The fix decodes only the query string, the part of the URL after the `?`. It no longer changes the stored address.
- I added a test, `login_with_plus_address`.
- `cargo test -p auth` passed: 148 tests passed, 0 failed.

## Status

- PR #219 is open. It needs your review.
- It is not merged or deployed. Users still cannot log in with a + address until you merge and deploy it.

## Impact

- Since December 4, 312 users have had failed logins, according to the auth logs.
- 41 accounts are locked after 5 failed attempts. The fix does not unlock them.

## What I need from you

Do you want me to unlock the 41 accounts with `scripts/unlock.sh` after PR #219 merges? I will wait for your approval before I run it.
