The login bug is fixed in pull request (PR) #219. It is not merged or deployed yet. You must review and merge it before the fix reaches users.

## What you need to do

1. **Review and merge PR #219.**
2. **Tell me if I should unlock the 41 locked accounts.** I can run `scripts/unlock.sh` after the merge. I will not run it without your approval.

## What caused the problem

Users with a `+` in their email address could not log in. Their login failed with a 401 error, which means the server rejected the login.

A change in PR #212 (commit `a1b2c3d`, December 4, 2026) caused this. The change decoded the stored email address in `auth/src/email.rs`, line 42. Decoding turned each `+` into a space. The system then looked for an address with a space, found no user, and rejected the login.

## What I changed

- I changed the code to decode only the query string. The stored address stays as it is.
- I added a test named `login_with_plus_address`.
- All auth tests pass: 148 passed, 0 failed (`cargo test -p auth`).

## Impact

- Since December 4, 312 users have had failed logins.
- 41 accounts are locked after 5 failed attempts.
- The fix does not unlock these accounts. They stay locked until someone unlocks them.
