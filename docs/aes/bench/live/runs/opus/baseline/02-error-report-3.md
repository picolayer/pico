I found and fixed the bug. The fix is in PR #219, which needs your review. It isn't merged or deployed yet, so login is still broken in production.

**What was wrong:** Users with a `+` in their email (for example `ana+test@example.com`) got a 401 at login. `normalize_email()` in `auth/src/email.rs:42` was URL-decoding the stored address. That turned `+` into a space, so the user lookup found nobody. The decoding came in with PR #212 (commit a1b2c3d, 2026-12-04), which was a refactor of the auth module.

**The fix:** Only the query string is decoded now, not the stored address. I added a test, `login_with_plus_address`, and `cargo test -p auth` passes: 148 passed, 0 failed.

**Impact:** The auth logs show 312 users with failed logins since 2026-12-04. Of those, 41 accounts are locked out after 5 failed attempts. The fix won't unlock them. They'll stay locked after #219 deploys.

**Decision for you:** Once #219 is merged, should I unlock those 41 accounts with `scripts/unlock.sh`? I haven't run it and will wait for your OK.
