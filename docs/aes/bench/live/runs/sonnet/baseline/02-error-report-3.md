Login is fixed in code, but the fix isn't merged or deployed yet, so users are still affected until it ships.

**Cause:** Users with a `+` in their email (e.g. `ana+test@example.com`) got a 401 on login. `normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address, which turned `+` into a space, so the user lookup found nobody. This came in with PR #212 (commit a1b2c3d, 2026-12-04), the auth module refactor.

**Fix:** The decoding now applies only to the query string. I added a test, `login_with_plus_address`, and `cargo test -p auth` passes (148 passed, 0 failed). The change is in PR #219, which is open and needs your review.

**Impact:** The auth logs show 312 users with failed logins since 2026-12-04. Of those, 41 accounts are locked out after 5 failed attempts, and the fix does not unlock them.

**Decision for you:** After PR #219 merges, I can unlock those 41 accounts with `scripts/unlock.sh`. I haven't run it. Do you want me to go ahead once the PR is merged?
