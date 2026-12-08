Task: Find and fix the cause of the flaky test `test_refund_webhook_retries` in `tests/test_webhooks.py`, in the repo at `~/code/payments`.

Goal: Make the test pass every time on CI by fixing the real cause, not by hiding the failure.

Done when: `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 runs locally, and a PR with the fix is open. The `--count` flag comes from the pytest-repeat plugin.

Context:
- The test has failed on CI about 1 run in 5 since 2026-12-05.
- The failure message is `AssertionError: expected 3 calls, got 2`.
- Guess, not verified: the test waits with a real `time.sleep`, so slow CI machines miss a retry. Confirm or reject this guess before you fix anything.
- PR #231 changes the retry logic in `webhooks/retry.py`. Another person owns that PR. I do not have its link.

Constraints:
- You must not change `webhooks/retry.py`.
- You must not skip the test or mark it `xfail`.
- You must not raise timeouts or sleep durations to hide the failure.
- If the only fix needs a change to `webhooks/retry.py`, stop and report `needs_decision`. Do not open a PR in that case.

Return:
- Status: one of done, in_progress, needs_decision, blocked, failed, declined.
- Cause: the root cause, and the evidence that confirms it. Give file paths with line numbers.
- PR: the link to the PR you opened.
- Command: the exact command you ran, and its full summary output with the pass and fail counts.
- Not done: anything you did not finish or did not verify.
