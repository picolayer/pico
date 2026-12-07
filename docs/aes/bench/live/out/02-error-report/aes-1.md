Users with a + in their email address can log in again once PR #219 is merged and deployed. The fix is not merged or deployed yet, and it needs your review.

Since 2026-12-04, login returned 401 for addresses like `ana+test@example.com`. The cause is `normalize_email()` in `auth/src/email.rs:42`. It URL-decoded the stored address, so the + became a space and the user lookup found nobody. PR #212 (commit `a1b2c3d`, 2026-12-04) added that decoding as part of an auth module refactor.

The fix decodes only the query string. I added a test, `login_with_plus_address`. `cargo test -p auth` shows 148 passed and 0 failed.

The auth logs show 312 users with failed logins since 2026-12-04. Of these, 41 accounts are locked out after 5 failed attempts. The fix does not unlock them. I can run `scripts/unlock.sh` on those 41 accounts after PR #219 merges.

May I unlock the 41 accounts once PR #219 merges?
