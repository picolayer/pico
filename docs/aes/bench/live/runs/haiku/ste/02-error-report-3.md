## Login problem: cause and fix

Some users could not log in. Users with a plus sign (+) in their email address got error 401.

The cause is the function `normalize_email()` in `auth/src/email.rs`, line 42. The function decodes the stored email address as a URL. The plus sign becomes a space, so the user lookup finds no account. This change came in with commit a1b2c3d (PR #212, 2026-12-04), a refactor of the auth module.

I changed the code to decode only the query string. I added the test `login_with_plus_address`. All 148 tests in `cargo test -p auth` pass.

## Current status

The fix is in PR #219. PR #219 is open. It is not merged and not deployed. Users with a plus sign in their email address still cannot log in until PR #219 merges and deploys.

Auth logs show 312 users with failed logins since 2026-12-04. The system locked 41 accounts after 5 failed attempts. The fix does not unlock these 41 accounts.

## Next steps

Review PR #219. Tell me when it is approved.

I can unlock the 41 accounts with `scripts/unlock.sh`. Do not run `scripts/unlock.sh` before PR #219 merges. The fix is not live, so the accounts fail again. After PR #219 merges, run `scripts/unlock.sh`. Tell me if you approve that I run it.
