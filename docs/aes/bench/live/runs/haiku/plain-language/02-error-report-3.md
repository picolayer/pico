# Login fix is ready for your review

The fix is in pull request (PR) #219. It is not merged or deployed yet. Login stays broken until you review and merge it.

## What went wrong

- Users with a plus sign (+) in their email address could not log in. The server returned a 401 (unauthorized) error.
- A change in PR #212 (commit a1b2c3d, December 4) started decoding stored email addresses. The decoding turned each + into a space. The system then could not find the account.
- The bug is in `normalize_email()` in `auth/src/email.rs`, line 42.

## What I changed

- The code now decodes only the query string. It no longer changes the stored address.
- I added a test, `login_with_plus_address`.
- All auth tests pass: 148 passed, 0 failed.

## Impact

- Since December 4, 312 users have had failed logins.
- 41 accounts are locked after 5 failed attempts. The fix does not unlock them.

## Next steps

1. Review and merge PR #219.
2. Approve unlocking the 41 accounts. I will then run `scripts/unlock.sh`.

Do you approve unlocking the 41 accounts after the merge?
