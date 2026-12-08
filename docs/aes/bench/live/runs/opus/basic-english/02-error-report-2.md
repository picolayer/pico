**Login is working again in the new code, but the change is not out yet.**

**What was wrong:** users with a + in their email (for example ana+test@example.com) got a 401 at login.

**Cause:** normalize_email() in auth/src/email.rs:42 did a URL-decode on the email from the database. So the + became a space, and the search for the user came up with no one. This decoding came in with PR #212 (commit a1b2c3d, 2026-12-04), when the auth module was given a new form.

**The change:** now only the query string is decoded. I put in a new test, login_with_plus_address. With `cargo test -p auth`, 148 tests went through and 0 went wrong.

**Where it is now:** the change is in PR #219. It is open, and it is for you to take a look at before it is merged. It is not merged and not deployed.

**Damage done:**
- 312 users had login attempts that went wrong from 2026-12-04.
- 41 accounts have a lock on them after 5 bad attempts. The change does not take these locks off.

**Question:** after PR #219 is merged, may I take the locks off the 41 accounts with scripts/unlock.sh? I will not do it till you say yes.
