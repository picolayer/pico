Your task: fix a flaky test in the repo at ~/code/payments, and open a pull request (PR) with the fix.

**The problem**
The test `test_refund_webhook_retries` in `tests/test_webhooks.py` fails on CI about 1 run in 5. It has done so since 2026-12-05. The error is:

`AssertionError: expected 3 calls, got 2`

**My guess (not verified)**
The test waits with real `time.sleep`, so a slow CI machine may miss a retry. Check this first. If the guess is wrong, find the real cause and tell me.

**Rules**
- Do not change the retry logic in `webhooks/retry.py`. Someone else is changing it in PR #231.
- Do not skip the test, mark it `xfail`, or raise timeouts to hide the failure.
- Fix the cause of the flakiness. For example, if real sleeping is the cause, control time in the test instead (fake clock, patched sleep, or similar).

**Done means**
1. This command passes 50 of 50 runs locally (it uses the pytest-repeat plugin):
   `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50`
2. A PR with the fix is open.

**What to send back**
- Status: done, or blocked and why.
- The cause of the flakiness, and whether my guess was right.
- The PR link.
- The exact command you ran, and its output.
- Anything you did not do or could not verify.
