Login was ungood for some users. I looked. I found cause. I fixed it. Fix is not yet live.

**Cause:** Users with plus sign in email (example: ana+test@example.com) could not login. Server gave 401. Function normalize_email() in auth/src/email.rs:42 URL-decoded stored address. Plus became space. User lookup findeded nobody. Decoding came in with PR #212 (commit a1b2c3d, 2026-12-04), auth refactor.

**Fix:** Decode only query string. New test login_with_plus_address added. `cargo test -p auth`: 148 passed, 0 failed.

**Status:** Fix is in PR #219. PR is open. Needs your review. Not merged. Not deployed.

**Affected:**
- 312 users have failed logins since 2026-12-04.
- 41 accounts are locked after 5 failed attempts.
- Fix does not unlock these 41 accounts.

**Next step:** After PR #219 merges, I can unlock the 41 accounts with scripts/unlock.sh. Do you approve this? I will not run it until you say yes.
