Your task: fix a flaky test in the repo at ~/code/payments, and open a pull request (PR) with the fix.

**The problem**
The test `test_refund_webhook_retries` in `tests/test_webhooks.py` fails on CI about 1 run in 5. It has done so since 2026-12-05. The error is:

`AssertionError: expected 3 calls, got 2`

**My guess about the cause (not verified)**
The test may wait with real `time.sleep`. A slow CI machine could then miss a retry. Please check this first. If it is wrong, find the real cause.

**Rules**
- Do not change the retry logic in `webhooks/retry.py`. Someone else is changing it in PR #231.
- Do not skip the test, mark it `xfail`, or raise timeouts to hide the problem. Fix the cause.

**Done means both of these are true**
1. This command passes 50 of 50 runs locally (it uses the pytest-repeat plugin):
   `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50`
2. A PR with the fix is open.

**What to send back**
- Status: done, partly done, or blocked.
- The cause of the flakiness, and whether my guess was right.
- The PR link.
- The exact command you ran, and its output.
- Anything you did not do, or could not do.
