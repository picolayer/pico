I found and fixed the login bug. The fix is in PR #219, which needs your review. It is not merged or deployed, so users with a + in their email still can't log in.

**Cause**
`normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored email address. That turned the + into a space, so the user lookup found nobody and login returned 401. The decoding came in with PR #212 (commit a1b2c3d, 2026-12-04), a refactor of the auth module.

**Fix**
The code now decodes only the query string. I added a test, `login_with_plus_address`. `cargo test -p auth` passes: 148 passed, 0 failed.

**Impact**
- 312 users have had failed logins since 2026-12-04.
- 41 of them are locked out after 5 failed attempts. The fix does not unlock them.

**What I need from you**
1. Review and merge PR #219.
2. Tell me if I may run `scripts/unlock.sh` to unlock the 41 accounts after the merge. I won't run it until you say yes.
