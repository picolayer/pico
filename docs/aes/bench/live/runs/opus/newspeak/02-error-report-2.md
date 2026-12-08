**Loginfix report.**

**Unworkful:** Users with + in email (ana+test@example.com) loginned unsuccessful; login returned 401.

**Cause:** `normalize_email()` in `auth/src/email.rs:42` URL-decoded stored address. + becamed space; userlookup finded nobody. Decoding comed with PR #212 (commit `a1b2c3d`, 2026-12-04), authmodule refactor.

**Fix:** Code now decodes querystring only. New test `login_with_plus_address`. `cargo test -p auth`: 148 passed, 0 failed.

**Status:** Fix is PR #219. Open, unmerged, undeployed. PR #219 needs your review.

**Harm:** Authlogs since 2026-12-04: 312 users failloginned. 41 accounts are locked after 5 failattempts. Fix does not unlock them.

**Proposal:** After PR #219 merges, I run `scripts/unlock.sh` to unlock 41 accounts. I act only with your OK. You OK?
