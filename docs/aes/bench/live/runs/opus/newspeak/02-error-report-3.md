**Loginfix report**

**Ungood:** Users with + in email (ana+test@example.com) unloginned. Login returned 401.

**Cause:** `normalize_email()` in `auth/src/email.rs:42` URL-decoded stored email. + becamed space. Userlookup finded nobody.

**Origin:** PR #212 (commit `a1b2c3d`, 2026-12-04), authrefactor, bringed decoding.

**Fix:** Decode querystring only. New test `login_with_plus_address`. `cargo test -p auth`: 148 passed, 0 failed.

**State:** Fix in PR #219. Open, unmerged, undeployed. PR #219 needs your review.

**Harm:**
- 312 users failed login since 2026-12-04.
- 41 accounts locked after 5 failed attempts. Fix unlocks them not.

**Ask:** After PR #219 merges, I unlock the 41 accounts with `scripts/unlock.sh`? I need your yes first.
