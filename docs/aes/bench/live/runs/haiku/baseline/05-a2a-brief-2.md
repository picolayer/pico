Investigate and fix a flaky test in the payments repo at `~/code/payments`.

**Problem:** `test_refund_webhook_retries` in `tests/test_webhooks.py` fails on CI about 1 run in 5, since 2026-12-05, with:
```
AssertionError: expected 3 calls, got 2
```

**My hypothesis (unverified):** The test waits using real `time.sleep`, so on slow CI machines the third retry may not happen before the assertion runs. Check this first, but confirm it with evidence before you fix anything.

**Constraints:**
- Do not change the retry logic in `webhooks/retry.py`. Another PR (#231, by someone else) is changing that file, and edits here will conflict with it.
- Do not skip the test, mark it `xfail`, or raise timeouts to hide the failure. The goal is to make the test deterministic and correct, not to make it pass by weakening it.
- Keep the change to the test and any test-only helpers unless you find a real bug elsewhere, in which case report it instead of fixing it.

**Done when both are true:**
1. `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally (this uses pytest-repeat).
2. A PR containing the fix is open.

**Report back with:**
- Status: done, or blocked, and why
- Root cause, with the evidence that supports it
- PR link
- The exact command you ran and its output
- Anything not done, and why
