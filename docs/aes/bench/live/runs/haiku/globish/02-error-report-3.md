Login is fixed in PR #219. It is open and needs your review. It is not merged or deployed yet.

**What was wrong**

Users with a `+` in their email could not log in. The login returned 401.

- Example: `ana+test@example.com` failed.
- The cause was `normalize_email()` in `auth/src/email.rs`, line 42.
- That function decoded the stored address as a URL. So `+` became a space.
- The lookup then found no user with that address.
- This came in with PR #212, commit `a1b2c3d`, on 2026-12-04. That PR was a refactor of the auth module.

**What I changed**

- The fix decodes only the query string. It no longer decodes the stored address.
- I added a test: `login_with_plus_address`.
- `cargo test -p auth` gives 148 passed, 0 failed.

**Users affected**

- The auth logs show 312 users with failed logins since 2026-12-04.
- 41 accounts are now locked after 5 failed attempts.
- The fix does not unlock these 41 accounts. They stay locked until someone unlocks them.

**What I need from you**

1. Please review PR #219.
2. Do you want me to unlock the 41 accounts with `scripts/unlock.sh` after PR #219 merges? Please answer yes or no.
