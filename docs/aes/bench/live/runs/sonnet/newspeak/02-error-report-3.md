Login fault found. Fix written, untested in prod.

**Fault:** Users with + in email (ana+test@example.com) got 401. normalize_email() in auth/src/email.rs:42 urldecoded the stored address. + became space. Userlookup found nobody. Fault came with PR #212 (commit a1b2c3d, 2026-12-04), authrefactor.

**Fix:** Decode querystring only. New test: login_with_plus_address. `cargo test -p auth`: 148 passed, 0 failed.

**Status:** Fix is in PR #219. PR #219 is open. Unmerged. Undeployed. Doubleplus need: your review.

**Damage:** Authlogs show 312 users with failedlogins since 2026-12-04. 41 accounts are locked after 5 failed tries. Fix does not unlock them.

**Ask:** After PR #219 merges, I run scripts/unlock.sh on the 41 accounts. Give your yes first?
