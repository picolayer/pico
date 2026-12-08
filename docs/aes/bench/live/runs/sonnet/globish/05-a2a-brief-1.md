Your task: fix a test that fails at random in the repo ~/code/payments.

**The problem**
- The test is `test_refund_webhook_retries` in `tests/test_webhooks.py`.
- It fails about 1 run in 5 on the automatic test system (CI). This started on 2026-12-05.
- The error is: `AssertionError: expected 3 calls, got 2`.
- The test passes some runs and fails others, so the cause is probably timing or order.

**My guess (I did not verify it)**
- The test waits with real `time.sleep`. A slow CI machine may miss one retry in that time.
- Check this first. If the guess is wrong, find the true cause and tell me.

**Rules**
- Do not change the retry logic in `webhooks/retry.py`. Another person changes that file in pull request #231.
- Do not skip the test.
- Do not mark it as expected to fail (xfail).
- Do not raise timeouts to hide the problem.
- Fix the test itself so it no longer depends on real time. For example, replace the real sleep with a fake clock or a mock.

**Done means both of these are true**
1. This command passes 50 of 50 runs on your machine (it uses the pytest-repeat plugin):
   `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50`
2. A pull request with your fix is open.

**What to send back to me**
- Status: done, or blocked, or partly done.
- The cause you found, and whether my guess was right.
- The link to your pull request.
- The exact command you ran and its full output.
- Anything you did not do, and why.

If you must change `webhooks/retry.py` to fix the problem, stop and tell me. Do not make that change yourself.
