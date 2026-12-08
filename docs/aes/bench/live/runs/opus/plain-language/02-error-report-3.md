I found and fixed the login bug. The fix is in PR #219, and it needs your review before it can merge. It is not deployed yet.

## What was wrong

Users with a "+" in their email address could not log in. For example, ana+test@example.com got a 401 (unauthorized) error.

The cause is in `normalize_email()` in `auth/src/email.rs`, line 42. The function decoded the stored email address as if it were part of a web address. That turned "+" into a space, so the user lookup found no match.

This started with PR #212 (commit a1b2c3d, merged 2026-12-04), which refactored the auth module.

## What I changed

- The code now decodes only the query string, not the stored email address.
- I added a test, `login_with_plus_address`.
- `cargo test -p auth`: 148 passed, 0 failed.

## Who was affected

- 312 users have had failed logins since 2026-12-04.
- 41 of those accounts are locked after 5 failed attempts. The fix does not unlock them. These users stay locked out until someone unlocks their accounts.

## What I need from you

1. **Review and merge PR #219.**
2. **Tell me if I may unlock the 41 accounts.** After PR #219 merges, I can unlock them with `scripts/unlock.sh`. I won't run it until you say yes.
