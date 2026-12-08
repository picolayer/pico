**Task: fix the flaky test `test_refund_webhook_retries` in `~/code/payments/tests/test_webhooks.py`**

**What we know**
- Since 2026-12-05, this test has failed on CI in about 1 of every 5 runs, with: `AssertionError: expected 3 calls, got 2`.
- My hypothesis, which I have not verified: the test waits with real `time.sleep`, so on slow CI machines the third retry has not happened when the assertion runs.

Confirm or reject that hypothesis before you change anything. If you find a different cause, follow the evidence and tell me what you found.

**Constraints**
- Do not modify `webhooks/retry.py`. Another author has PR #231 open, which changes that retry logic, and edits there would conflict with it. If the fix seems to require changes in `retry.py`, stop and report back to me.
- Do not skip the test, mark it `xfail`, or raise timeouts or sleep durations to hide the failure. The fix should make the test deterministic. For example, the test could control time or the sleep call instead of depending on how fast the machine runs.

**Done when**
1. `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 runs locally. The `--count` flag needs pytest-repeat, so install it if it's missing.
2. A PR with the fix is open.

**Report back**
- Status: done, partial, or blocked.
- Cause: what actually made the test flaky, and the evidence that showed it.
- The PR link.
- The exact command you ran and its output, at least the summary line.
- Anything you did not finish, and why.
