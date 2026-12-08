Task: Fix the flaky test `test_refund_webhook_retries` in `tests/test_webhooks.py` in the repo at `~/code/payments`.

Goal: Make the test pass reliably on CI by fixing the cause of the flakiness, without hiding the failure.

Done when: `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 runs locally, and a PR with the fix is open. The `--count` flag comes from the pytest-repeat plugin.

Context: Since 2026-12-05, the test fails on CI in about 1 of 5 runs.

Context: The failure message is `AssertionError: expected 3 calls, got 2`.

Context: My guess, not verified: the test waits with a real `time.sleep`, so a slow CI machine misses a retry before the assertion runs. Check this before you rely on it.

Context: PR #231, owned by another person, is changing the retry logic in `webhooks/retry.py`. You can read it with `gh pr view 231` from `~/code/payments`.

Constraints: You must not change `webhooks/retry.py`.

Constraints: You must not skip the test, mark it `xfail`, or raise timeouts to hide the failure.

Return: Status, one of done, in_progress, needs_decision, blocked, failed or declined.

Return: The cause you found, and how you confirmed it.

Return: The link to the PR you opened.

Return: The exact command you ran and its full output.

Return: Anything not done. If the fix needs a change to `webhooks/retry.py`, stop and report needs_decision instead of making the change.
