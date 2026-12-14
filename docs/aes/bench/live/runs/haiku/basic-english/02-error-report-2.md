The login problem is now solved in the code, but the change is not yet live.

**What was wrong:** Users with a + in their email address, such as ana+test@example.com, could not log in. The server returned 401. The function `normalize_email()` in `auth/src/email.rs` (line 42) decoded the stored address. This turned the + into a space, so the user lookup found no account. This change came in with PR #212 (commit a1b2c3d, 4 December 2026), a refactor of the auth module.

**The fix:** The code now decodes only the query string, so stored addresses keep their +. I added a test, `login_with_plus_address`. `cargo test -p auth` gives 148 passed, 0 failed.

**Status:** The fix is in PR #219. It is open and needs your review. It is not merged or deployed.

**Accounts affected:** The logs show 312 users with failed logins since 4 December. 41 accounts are locked after 5 failed attempts. The fix does not unlock them.

**Next step:** After PR #219 merges, I can unlock the 41 accounts with `scripts/unlock.sh`. Do you want me to go ahead? I will wait for your OK before I do this.
