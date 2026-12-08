Task: put right a test that goes wrong by chance, in the repo ~/code/payments.

The test is test_refund_webhook_retries in tests/test_webhooks.py.

What we see: on CI the test has failed in about 1 run in 5 since 2026-12-05. The error is:
AssertionError: expected 3 calls, got 2

My guess, not tested: the test waits with a real time.sleep, so on a slow CI machine a retry may come too late for the test. See if this is true before you make any change. If the cause is something else, say so.

Limits:
- Do not make any change to webhooks/retry.py. Another person has PR #231, which is changing it.
- Do not skip the test, do not mark it xfail, and do not make the timeouts longer to cover the fault. Put right the real cause.

The work is done when both of these are true:
1. This command gives 50 passes out of 50 on your machine (it needs pytest-repeat):
   pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50
2. A PR with the fix is open.

Send back:
- Status (done, or not done)
- The cause
- The PR link
- The command you used, and its full output
- Anything you did not do
