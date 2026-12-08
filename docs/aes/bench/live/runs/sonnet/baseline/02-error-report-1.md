Login is fixed in code, but the fix isn't live yet: PR #219 is open and needs your review before it can be merged and deployed.

**What was wrong:** Users with a `+` in their email (e.g. `ana+test@example.com`) got a 401 on login. `normalize_email()` in `auth/src/email.rs:42` was URL-decoding the stored address, which turned the `+` into a space, so the user lookup found nobody. This came in with PR #212 (commit a1b2c3d, 2026-12-04), the auth module refactor.

**The fix:** Decoding now applies only to the query string. I added a test, `login_with_plus_address`, and `cargo test -p auth` passes (148 passed, 0 failed).

**Impact:** The auth logs show 312 users with failed logins since 2026-12-04. Of those, 41 accounts are now locked out after 5 failed attempts. The fix does not unlock them, so those users will still be blocked after deploy.

**Decision for you:** I can unlock the 41 accounts with `scripts/unlock.sh` once PR #219 is merged. I haven't run it and won't without your OK. Do you want me to go ahead after the merge?

**Next steps:**
1. Review and merge PR #219.
2. Deploy.
3. Tell me if I should run the unlock script.
