## Summary

The login fault is fixed in a branch. The fix is not merged or deployed.

## Cause

Users with a plus sign (+) in their email address could not login. The API returned 401. The function normalize_email() in auth/src/email.rs, line 42, decoded the stored address. This changed the plus sign to a space. The user lookup then found no account. The change came with PR #212 on 2026-12-04, a refactor of the auth module.

## Fix

PR #219 decodes only the query string. It adds the test login_with_plus_address. The command `cargo test -p auth` gives 148 passed and 0 failed.

## Impact

Since 2026-12-04, 312 users had failed logins. 41 accounts are locked after 5 failed attempts. The fix does not unlock these accounts.

## Next steps

Review PR #219. It is open and needs your review.

Do not run scripts/unlock.sh before PR #219 is merged. The fix is not live, so users can fail to login again.

After PR #219 is merged, tell me if I can run scripts/unlock.sh for the 41 locked accounts.
