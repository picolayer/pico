**USER, CLAUDE, LOGIN FAILURE — CAUSE FOUND**

1. Affected: users with `+` in email address (example `ana+test@example.com`). Login returns 401.
2. Cause: `normalize_email()` at `auth/src/email.rs:42` URL-decodes the stored address. `+` becomes space. User lookup finds nobody.
3. Origin: PR #212, commit `a1b2c3d`, 2026-12-04, auth module refactor.

---

**USER, CLAUDE, FIX STATUS**

1. Fix: decode query string only. New test `login_with_plus_address`.
2. `cargo test -p auth`: 148 passed, 0 failed.
3. Fix is in PR #219, open. NOT merged. NOT deployed. REQUEST your review.

---

**USER, CLAUDE, IMPACT**

1. Auth logs: 312 users with failed logins since 2026-12-04.
2. 41 accounts locked out after 5 failed attempts. Fix does NOT unlock them.
3. REQUEST approval: after PR #219 merges, unlock 41 accounts with `scripts/unlock.sh`. Reply AFFIRM or NEGATIVE.
