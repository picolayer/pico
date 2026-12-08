Task: Fix the flaky test `test_refund_webhook_retries` in `tests/test_webhooks.py` in the repo at `~/code/payments`.

Goal: Make the test pass on every run, on slow and fast machines, without hiding the failure.

Done when: `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally, and a PR with the fix is open. The `--count` flag comes from pytest-repeat.

Context: Since 2026-12-05, the test fails on CI in about 1 of 5 runs with `AssertionError: expected 3 calls, got 2`. Guess, not verified: the test waits with a real `time.sleep`, so slow CI machines miss a retry. If so, one possible fix is to mock or control time in the test instead of sleeping. Confirm the cause before you fix it.

Constraints:
- You must not change the retry logic in `webhooks/retry.py`, because PR #231 in the payments repo changes that file. Another person owns that PR. I do not have its link.
- You must not skip the test, mark it `xfail`, or raise timeouts to hide the failure.
- Limit your changes to the test code and test helpers. If the fix needs a change outside them, stop and report with Status `needs_decision`.

Return:
- Status: one of done, in_progress, needs_decision, blocked, failed, declined.
- Cause: the confirmed cause, with file paths and line numbers. Mark it as a guess if you did not confirm it.
- PR: the link to the PR you opened.
- Evidence: the exact command you ran and its full summary output, including the pass count out of 50.
- Not done: anything you did not finish or did not check.
