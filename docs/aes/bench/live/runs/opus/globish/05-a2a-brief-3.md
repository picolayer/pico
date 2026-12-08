**Task: Fix the flaky test `test_refund_webhook_retries`**

**Where**
- Repo: `~/code/payments`
- Test: `test_refund_webhook_retries` in `tests/test_webhooks.py`

**The problem**
This test fails on CI about 1 run in 5. It started to fail on 2026-12-05. The error is:

```
AssertionError: expected 3 calls, got 2
```

**My guess (I have not checked it)**
The test waits with real `time.sleep`. CI machines can be slow. So the test may stop waiting before the third retry happens. Please check this guess first. It may be wrong. If you find a different cause, fix that cause, and tell me what you found.

Also look at what changed around 2026-12-05. That change may explain why the failures started.

**Rules: please follow all of them**
1. Do not change the retry logic in `webhooks/retry.py`. Another person is changing that file in PR #231. Change only the test, or test helpers, or test fixtures.
2. Do not skip the test.
3. Do not mark the test `xfail`.
4. Do not make timeouts or sleep times longer to hide the problem. The fix must remove the cause, not make it rarer.

If you think the only real fix needs a change in `webhooks/retry.py`, stop. Do not make that change. Tell me why, and I will talk to the owner of PR #231.

**When the task is done**
Both of these must be true:
1. This command passes 50 of 50 runs on your local machine:
   ```
   pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50
   ```
   (`--count` comes from the `pytest-repeat` plugin. Install it if it is missing.)
2. A pull request with the fix is open.

**What to send back to me**
- **Status:** done, or not done.
- **Cause:** what really made the test flaky. Say if my guess was right or wrong.
- **PR link.**
- **Command and output:** the exact command you ran, and its output. At least give the summary line that shows the number of passed runs.
- **Not done:** anything you did not finish, and the reason.
