Loginfix doneful. Mergeask, unlockask follow.

**Whatwrong:** Users with + in email (ana+test@example.com) unlogged. Login gived 401.

**Cause:** `normalize_email()` in `auth/src/email.rs:42` URL-decoded stored address. + becamed space. Userlookup finded nobody.

**Start:** PR #212 (commit `a1b2c3d`, 2026-12-04), authrefactor, bringed decoding.

**Fix:** Decode only querystring. New test `login_with_plus_address`. `cargo test -p auth`: 148 passed, 0 failed.

**State:** Fix in PR #219. Open, unmerged, undeployed. Needs your review.

**Harm:** Authlogs since 2026-12-04: 312 users failed login. 41 accounts locked after 5 failed tries. Fix unlocks them not.

**Ask:**
1. Review and merge PR #219.
2. After merge, I run `scripts/unlock.sh` for the 41 accounts? I wait your yes.
