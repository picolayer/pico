Your task: find the cause of a flaky test and fix it. Then open a pull request with the fix.

**Where to work**
The repository is at ~/code/payments. The test is `test_refund_webhook_retries` in `tests/test_webhooks.py`.

**The problem**
The test fails on CI about 1 run in 5. It has failed this way since 2026-12-05. The error is:

`AssertionError: expected 3 calls, got 2`

**My guess about the cause**
I have not verified this. I think the test waits with real `time.sleep`. On a slow CI machine, the test may check the call count before the third retry happens. Please test this guess first. It may be wrong. If it is wrong, find the real cause.

**Rules**
- Do not change the retry logic in `webhooks/retry.py`. Another person is changing that file in PR #231.
- Do not skip the test.
- Do not mark the test as `xfail`.
- Do not raise timeouts to hide the problem.
- Fix the cause. For example, if real sleep is the cause, the test can use a fake clock or a mock for time, so it does not depend on real time.

**When you are done**
The work is done when both of these are true:
1. This command passes 50 of 50 runs on your machine (it uses pytest-repeat):
   `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50`
2. A pull request with the fix is open.

**What to send back to me**
- Status: done, or not done.
- The cause you found. Say if my guess was right or wrong, and how you checked.
- The link to the pull request.
- The exact command you ran, and its output.
- Anything you did not do, or anything you are unsure about.

If you find that the fix needs a change to `webhooks/retry.py`, stop. Do not make the change. Tell me why instead.
