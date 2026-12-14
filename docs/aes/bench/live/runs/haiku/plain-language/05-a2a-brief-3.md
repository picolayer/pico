**Task: Fix the flaky test `test_refund_webhook_retries`**

Find the cause of the flaky test and fix it. Then open a pull request (PR) with the fix.

**You are done when both of these are true:**

1. This command passes 50 of 50 runs on your machine:
   `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50`
   (This command uses the pytest-repeat plugin.)
2. A PR with the fix is open.

**Background**

- Repo: `~/code/payments`
- Test: `test_refund_webhook_retries` in `tests/test_webhooks.py`
- On the continuous integration (CI) server, the test fails about 1 run in 5. It has failed this way since 2026-12-05.
- Failure message: `AssertionError: expected 3 calls, got 2`
- My guess, not yet checked: the test waits with real `time.sleep`. On slow CI machines, the wait ends before the third retry happens. Confirm or rule this out. Do not assume it is correct.

**Rules**

- Do not change the retry logic in `webhooks/retry.py`. Another person's PR, #231, is changing that file. If the fix must touch that file, stop and report to me.
- Do not skip the test.
- Do not mark the test as expected to fail (`xfail`).
- Do not raise timeouts to hide the failure.

**Steps**

1. Read the test and the code it calls.
2. Run the command in "You are done when" item 1 before you change anything. Record the result.
3. Find the cause of the failure.
4. Fix the cause. For example, the test can wait for a condition or use a fake clock instead of real time. Choose the fix that removes the timing dependence.
5. Run the command again. It must pass 50 of 50.
6. Open a PR with the fix.

**Report back with:**

- Status: done or not done
- Cause: what was wrong, and how you confirmed it
- PR link
- The exact command you ran, and its output
- Anything not done, and why
