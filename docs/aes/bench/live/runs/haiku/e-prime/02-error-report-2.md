I found the cause and wrote a fix in PR #219, which needs your review. Nothing has merged or deployed yet.

**What broke:** `normalize_email()` in `auth/src/email.rs:42` URL-decoded stored addresses, which turned every `+` into a space. A lookup for `ana+test@example.com` found no user, so login returned 401. Commit a1b2c3d (PR #212, 2026-12-04, auth refactor) introduced the decoding.

**The fix:** The function now decodes only the query string. I added a regression test, `login_with_plus_address`. `cargo test -p auth` passes: 148 passed, 0 failed.

**Affected users:** The auth logs show 312 users with failed logins since 2026-12-04. Of these, 41 accounts locked after 5 failed attempts. The fix does not unlock them.

**Next steps:**
1. Review and merge PR #219.
2. After the merge, I can run `scripts/unlock.sh` to unlock the 41 accounts. Do you want me to proceed?
