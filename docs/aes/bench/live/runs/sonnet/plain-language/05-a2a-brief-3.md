**Task: fix the flaky test `test_refund_webhook_retries`**

Work in the repo at `~/code/payments`. Find why the test `test_refund_webhook_retries` in `tests/test_webhooks.py` fails at random, fix the cause, and open a PR with the fix.

**What we know**
- The test fails on CI about 1 run in 5. It started on 2026-12-05.
- The error is `AssertionError: expected 3 calls, got 2`.
- I have a guess, but I have not checked it. The test may wait with real `time.sleep`, so a slow CI machine could miss a retry. Verify this before you rely on it. If the cause is something else, fix that instead.

**Rules**
- Do not change the retry logic in `webhooks/retry.py`. Someone else is changing it in PR #231.
- Do not skip the test.
- Do not mark the test `xfail`.
- Do not raise timeouts to hide the failure.
- Fix the test so it no longer depends on real elapsed time. For example, control the clock or the waiting in the test, and keep the test checking the same behavior.

**Done means both of these are true**
1. This command passes 50 of 50 runs locally (it uses the pytest-repeat plugin):
   `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50`
2. A PR with the fix is open.

**What to send back**
- Status: done, partly done, or blocked.
- The cause you found, and whether my guess was right.
- The PR link.
- The exact command you ran and its output.
- Anything you did not do, and why.

If you cannot fix the test without touching `webhooks/retry.py`, stop and tell me. Do not edit that file.
