You are a worker agent. Your task is to find and fix a test that sometimes fails.

Background:
- Repository: ~/code/payments
- Test file: tests/test_webhooks.py
- Test name: test_refund_webhook_retries
- Since 2026-12-05, this test fails about 1 time in 5 in the automatic test runs on the server.
- The failure message is: AssertionError: expected 3 calls, got 2
- Our guess, not checked yet: the test waits with real time.sleep. A slow machine may not finish the retry before the test checks the call count. Please check this first.

Rules:
- Do not change the retry logic in webhooks/retry.py. Another person is changing that file in pull request #231.
- Do not skip the test.
- Do not mark the test as expected to fail (pytest xfail).
- Do not raise timeouts to hide the failure.
- Fix the real cause. If the cause is the test, you may replace the fixed waits with a way to wait for the retry calls, or control the clock in the test.

Done means both of these are true:
1. This command passes 50 of 50 runs on your machine. It needs the pytest-repeat package:
   pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50
2. A pull request with the fix is open.

Report back:
- Status: done or not done.
- Cause: what you found, and how sure you are.
- Pull request link.
- The exact command you ran and its full output. Include the final summary line.
- Anything not done, and why.
