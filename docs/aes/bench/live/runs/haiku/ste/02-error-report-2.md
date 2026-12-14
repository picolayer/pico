The login problem is found, and a correction is ready. It is not merged or deployed yet.

Users with a plus sign (+) in their email address could not log in. The server returned error 401. The cause is the function `normalize_email()` in `auth/src/email.rs`, line 42. This function decodes the stored address as a URL. The plus sign becomes a space, so the user lookup finds no account.

This change came with pull request #212 (commit a1b2c3d) on 2026-12-04. That pull request refactored the auth module.

The correction decodes only the query string. A new test, `login_with_plus_address`, checks this case. All 148 tests in the auth package pass. To run them, enter:

`cargo test -p auth`

The correction is in pull request #219. This pull request is open and needs your review.

Since 2026-12-04, 312 users had failed logins. 41 accounts are locked after five failed attempts. The correction does not unlock these accounts.

I can unlock the 41 accounts with `scripts/unlock.sh`, but only after pull request #219 merges. Warning: Do not run `scripts/unlock.sh` before pull request #219 merges. Tell me if you agree, and I will run the script after the merge.
