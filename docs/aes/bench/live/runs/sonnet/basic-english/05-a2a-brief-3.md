Task: make a test steady in the repo ~/code/payments.

The test is test_refund_webhook_retries, in tests/test_webhooks.py. On CI it goes wrong in about 1 run of 5, from 2026-12-05. The error is:
AssertionError: expected 3 calls, got 2

My guess, not tested by me: the test makes use of real time.sleep for its time gaps, so a slow CI machine may be too late for a retry. Do not take this as true. See the test and get the real cause first, then make the fix.

Rules:
- Do not make any change to the retry logic in webhooks/retry.py. Another person has PR #231 open for that.
- Do not skip the test, do not put an xfail on it, and do not make the timeouts longer to cover the trouble. Make the test right at the root.

The work is done when both of these are true:
1. This command gives a pass in 50 of 50 runs on your machine (pytest-repeat):
   pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50
2. A PR with your fix is open.

Send me back:
- the status
- the cause
- the PR link
- the command you put in, and the output it gave
- anything you did not do
