Task: a test in ~/code/payments goes wrong at times. Make it right.

The test is test_refund_webhook_retries in tests/test_webhooks.py.

What we see: on CI it goes wrong about 1 run in 5, from 2026-12-05. The error is:
AssertionError: expected 3 calls, got 2

My guess, not tested: the test has a real time.sleep in it, so on a slow CI machine a retry comes too late. See if this is true before you make any change. If it is not the cause, say so and get the true cause.

Rules:
- Do not make any change to webhooks/retry.py. Another person has PR #231 open, and it changes that file.
- Do not put a skip or an xfail mark on the test.
- Do not make timeouts longer to hide the trouble.
- Your change must go to the cause of the trouble.

Done when both of these are true:
1. This command gives 50 passes out of 50 on your machine (it needs pytest-repeat):
   pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50
2. A PR with your change is open.

Send back to me:
- Status: done or not done
- The cause
- The PR link
- The command and its full output
- Anything you did not do
