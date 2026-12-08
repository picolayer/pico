**Task: Fix the flaky test `test_refund_webhook_retries`**

**Goal**
Make the test `test_refund_webhook_retries` stable. Then open a pull request (PR) with the fix.

**Where**
- Repo: `~/code/payments`
- Test file: `tests/test_webhooks.py`
- Test name: `test_refund_webhook_retries`

**What we know**
- The test fails on CI about 1 run in 5.
- The failures started on 2026-12-05.
- The error is: `AssertionError: expected 3 calls, got 2`

**My guess (not checked)**
I think the test waits with a real `time.sleep`. On slow CI machines, the test may stop waiting before the third retry happens. Please check this guess. It may be wrong. Find the real cause before you change code.

It may also help to look at what changed around 2026-12-05.

**Rules: you must not do these things**
1. Do not change the retry logic in `webhooks/retry.py`. Another person is changing that file in PR #231.
2. Do not skip the test.
3. Do not mark the test `xfail`.
4. Do not make timeouts or sleep times longer to hide the problem.

The fix must remove the cause of the flaky result. It must not only make the failure less frequent.

A good fix will probably live in the test code. For example, you could control time in the test, so it does not depend on the speed of the machine. If you think the only correct fix needs a change in `webhooks/retry.py`, stop. Do not make that change. Tell me why in your report.

**When the task is done**
The task is done when both of these are true:
1. This command passes 50 of 50 runs on your local machine:
   ```
   pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50
   ```
   The `--count` option comes from `pytest-repeat`. If it is not installed, install it.
2. A PR with the fix is open.

**What to send back to me**
- **Status:** done, or not done.
- **Cause:** the real cause of the flaky result, and how you found it. Say if my `time.sleep` guess was right or wrong.
- **PR link.**
- **Command and output:** the exact command you ran, and its output. The output must show the 50 of 50 result.
- **Not done:** anything you did not finish, and why.
