I fixed the login bug, but the fix is not live yet. PR #219 needs your review and merge.

**What was wrong**
Users with a + in their email (for example, ana+test@example.com) got a 401 error at login. The function `normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address. That turned the + into a space, so the user lookup found no one.

PR #212 (commit a1b2c3d, 2026-12-04) added the decoding during the auth refactor.

**What I changed**
The code now decodes only the query string. I added a test, `login_with_plus_address`. Running `cargo test -p auth` gives 148 passed, 0 failed.

**Impact**
The auth logs show 312 users with failed logins since 2026-12-04. Of those, 41 accounts are locked after 5 failed attempts. The fix does not unlock them.

**What I need from you**
1. Review and merge PR #219, then deploy it.
2. Tell me if I may run `scripts/unlock.sh` to unlock the 41 accounts after the merge. I will not run it until you say yes.
