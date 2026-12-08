# Login failure for addresses with a "+": cause found and PR #219 ready for review

I found the cause of the login problem and wrote a change to correct it. The change is in PR #219. It is not merged or deployed. Please review it.

**Problem**

Login failed for users with a "+" in their email address, for example ana+test@example.com. For these users, login returned 401.

**Cause**

The function `normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address. This changed the "+" to a space. Thus, the user lookup did not find the user.

PR #212 (commit `a1b2c3d`, 2026-12-04) added this decoding. PR #212 was a refactor of the auth module.

**Change**

- The function now decodes only the query string.
- I added the test `login_with_plus_address`.
- I ran `cargo test -p auth`. The result was 148 tests passed and 0 tests failed.

**Locked accounts**

The auth logs show 312 users with failed logins since 2026-12-04. The system locked 41 of these accounts after 5 failed attempts. PR #219 does not unlock these accounts.

After PR #219 merges, I can unlock the 41 accounts with `scripts/unlock.sh`. I did not do this yet because I need your approval first.

**Steps for you**

1. Review PR #219.
2. Merge and deploy PR #219.
3. Tell me if I can run `scripts/unlock.sh` for the 41 accounts.

CAUTION: Do not unlock the accounts before the change is live. If you do, the failed logins can lock the accounts again.
