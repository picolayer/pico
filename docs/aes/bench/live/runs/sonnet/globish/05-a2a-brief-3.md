Your task is to fix a flaky test in the repository at ~/code/payments.

**The problem**
- The test is `test_refund_webhook_retries` in `tests/test_webhooks.py`.
- It fails on the automatic test server about 1 run in 5. This began on 2026-12-05.
- The error is: `AssertionError: expected 3 calls, got 2`.

**My guess about the cause**
- I have not checked this guess, so please verify it first.
- I think the test waits with real `time.sleep`. A slow machine may then miss one retry.
- The cause may be something else. Find the real cause before you change anything.

**Rules**
- Do not change the retry logic in `webhooks/retry.py`. Another person is changing that file in pull request #231.
- Do not skip the test.
- Do not mark the test as `xfail`.
- Do not raise timeouts to hide the problem.
- Fix the cause in the test itself. For example, replace the real waiting with a fake clock or a controlled wait.

**When the work is done**
- This command must pass 50 of 50 runs on your machine: `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50`. It uses the pytest-repeat plugin.
- A pull request with your fix must be open.

**What to send back**
1. Status: done, partly done, or blocked.
2. The cause you found.
3. The link to your pull request.
4. The exact command you ran, and its output.
5. Anything you did not do, and the reason.

If you cannot fix the test without changing `webhooks/retry.py`, stop. Tell me why, and do not change that file.
