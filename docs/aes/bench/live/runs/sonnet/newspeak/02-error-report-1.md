Login fault found and fixed. Fix not yet live.

**Fault:** Users with + in email (ana+test@example.com) had 401 on login. normalize_email() in auth/src/email.rs:42 URL-decoded the stored address. + became space. Lookup found nobody. PR #212 (commit a1b2c3d, 2026-12-04) brought in the decoding.

**Fix:** Decode query string only. New test: login_with_plus_address. `cargo test -p auth`: 148 passed, 0 failed.

**Status:** PR #219 is open and needs your review. Unmerged, undeployed.

**Damage:** Authlogs show 312 users with failed logins since 2026-12-04. 41 accounts are locked after 5 failed tries. The fix does not unlock them.

**Ask:** After PR #219 merges, do you OK me to run scripts/unlock.sh on the 41 accounts? I will not run it without your OK.
