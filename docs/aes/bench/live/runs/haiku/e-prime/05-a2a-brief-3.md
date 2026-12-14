Fix a flaky test in the payments repo.

**Location:** `~/code/payments`. The test is `test_refund_webhook_retries` in `tests/test_webhooks.py`.

**Observed behavior:** Since 2026-12-05, CI failed this test in about 1 run out of 5, with:

```
AssertionError: expected 3 calls, got 2
```

**Hypothesis (unverified):** The test waits with real `time.sleep`. On slow CI machines, the retry may not complete before the assertion runs. Please check this first. If the evidence disproves it, report what you found and continue from there.

**Constraints:**
- Do not change the retry logic in `webhooks/retry.py`. Another engineer's PR #231 changes that file, so keep your diff out of it.
- Do not skip the test, mark it xfail, or raise timeouts to hide the failure. Fix the cause.
- Limit your changes to the test file and any test helpers it needs.

**Done when both are true:**
1. `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 runs locally. (This uses pytest-repeat.)
2. A PR with the fix is open.

**Report back with:**
- Status: done, partial, or blocked
- Root cause
- PR link
- The exact command you ran and its full output
- Anything you did not finish, and why
