I found and fixed the login bug. The fix sits in **PR #219**, which needs your review. I haven't merged or deployed it.

**What broke**
- Users with a `+` in their email (e.g. `ana+test@example.com`) got a 401 when they tried to log in.
- `normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address. That turned `+` into a space, so the user lookup found nobody.
- PR #212 (commit `a1b2c3d`, 2026-12-04) introduced the decoding as part of the auth module refactor.

**The fix (PR #219)**
- `normalize_email()` now decodes only the query string.
- I added a test: `login_with_plus_address`.
- `cargo test -p auth`: 148 passed, 0 failed.

**Who it affected**
- Auth logs show 312 users with failed logins since 2026-12-04.
- 41 of those accounts hit the 5-failed-attempt lockout. The fix won't unlock them. They stay locked until someone unlocks them.

**What I need from you**
1. Review and merge PR #219.
2. Tell me whether you want me to unlock the 41 accounts. I can run `scripts/unlock.sh` once #219 merges, but I'll wait for your OK first.
