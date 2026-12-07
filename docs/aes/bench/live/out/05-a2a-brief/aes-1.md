Task: Fix the flaky test `test_refund_webhook_retries` in `tests/test_webhooks.py` in the repo at `~/code/payments`.
Goal: Make the test pass on every run without hiding the failure.
Done when: `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally, and a pull request (PR) with the fix is open.
Context: The test has failed on CI about 1 run in 5 since 2026-12-05. The error is `AssertionError: expected 3 calls, got 2`. My guess, not verified: the test waits with a real `time.sleep`, so slow CI machines miss a retry. Confirm or reject this guess before you fix anything. The `--count` flag comes from pytest-repeat.
Constraints: Do not change the retry logic in `webhooks/retry.py`, because PR #231, owned by someone else, is changing it. Do not skip the test, mark it `xfail`, or raise timeouts to hide the failure.
Return: Status (one of done, in_progress, needs_decision, blocked, failed, declined), the cause you found with evidence, the PR link, the exact command you ran with its output, and anything not done.
