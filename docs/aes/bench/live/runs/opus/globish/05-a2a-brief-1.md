**Task: Fix the flaky test `test_refund_webhook_retries`**

**Where**
- Repo: `~/code/payments`
- Test: `test_refund_webhook_retries` in `tests/test_webhooks.py`

**The problem**
This test fails on CI about 1 run in 5. It started on 2026-12-05. The error is:

```
AssertionError: expected 3 calls, got 2
```

**My guess (I did not check it)**
The test waits with real `time.sleep`. Slow CI machines may then miss one retry before the test checks the count. This is only a guess. Find the real cause. If the cause is different, tell me.

Also look at what changed near 2026-12-05. That date may help you find the cause.

**Rules: read these carefully**
1. Do not change the retry logic in `webhooks/retry.py`. Another person is changing that file in PR #231. Your change must not touch it.
2. Do not skip the test.
3. Do not mark the test `xfail`.
4. Do not make timeouts or wait times longer to hide the failure.

You may change the test itself. For example, you may control time in the test, or wait for a clear event. Do not use real sleeps. If the only real fix needs a change in `webhooks/retry.py`, stop. Tell me, and do not make that change.

**When the task is done**
Both of these must be true:
1. This command passes 50 of 50 runs on your local machine. It uses pytest-repeat:
   ```
   pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50
   ```
2. A PR with the fix is open.

**What to send back to me**
- Status: done, or not done.
- Cause: the real cause of the failure, and how you know it.
- PR link.
- The exact command you ran, and its output. At a minimum, include the final summary lines.
- Anything you did not do, and the reason.
