I found the cause and wrote a fix, which now waits on your review.

**What broke:** Users with a `+` in their email address (e.g. `ana+test@example.com`) got a 401 on login. `normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address, which turned `+` into a space, so the user lookup found nobody. PR #212 (commit `a1b2c3d`, 2026-12-04) introduced the decoding as part of the auth module refactor.

**Fix:** PR #219 decodes only the query string and adds a test, `login_with_plus_address`. `cargo test -p auth` reports 148 passed, 0 failed.

PR #219 remains open. Nobody has merged or deployed it yet, so production still has the bug until you review and merge it.

**Impact:** Auth logs show 312 users with failed logins since 2026-12-04. Of those, 41 hit the 5-attempt limit, and their accounts remain locked. The fix won't unlock them.

**Your call:** After PR #219 merges, I can unlock those 41 accounts with `scripts/unlock.sh`. Do you want me to do that?
