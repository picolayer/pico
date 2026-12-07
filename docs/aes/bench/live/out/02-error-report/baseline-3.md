# Fixed: login failed for emails containing `+`; PR #219 needs your review

Users with a `+` in their email (e.g. `ana+test@example.com`) got a 401 on login. Nothing is merged or deployed yet.

**Cause:** `normalize_email()` in `auth/src/email.rs:42` URL-decoded the stored address. The `+` became a space, so the user lookup found no one. The decoding came in with PR #212 (`a1b2c3d`, the auth refactor on 2026-12-04).

**Fix:** The code now decodes only the query string. I added a test, `login_with_plus_address`. `cargo test -p auth` passes: 148 passed, 0 failed.

**Impact since 2026-12-04:**
- 312 users had failed logins. I haven't checked how many of those were `+` addresses.
- 41 accounts are locked after 5 failed attempts. The fix does not unlock them.

## Decision: unlock the 41 accounts?

- **Option:** Once PR #219 merges, I run `scripts/unlock.sh` on the 41 accounts.
- **Pro:** Those users can log in as soon as the fix is live, with no support tickets.
- **Con:** Some of the 41 lockouts may be real brute-force attempts, not this bug. I can first narrow the list to `+` addresses only.
- **Undo:** Lock the accounts again.

I'll wait for your OK before running it.

I opened the fix as PR #219, but your usual flow is to push straight to main. Should I merge it to main myself?
