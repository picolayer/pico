Task: Fix the flaky test `test_refund_webhook_retries` in `tests/test_webhooks.py` in the repo at `~/code/payments`.

Goal: Make the test pass on every run, by fixing the real cause and not by hiding it.

Done when: `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally, and a PR (pull request) with the fix is open.

Context:
- The test fails on CI (continuous integration) about 1 run in 5, starting 2026-12-05 (time zone not recorded).
- The failure message is `AssertionError: expected 3 calls, got 2`.
- Guess, not verified: the test waits with a real `time.sleep`, so slow CI machines miss a retry. Confirm or rule this out before you fix anything.
- The `--count` flag comes from pytest-repeat. Install it if it is missing.

Constraints:
- Do not change the retry logic in `webhooks/retry.py`. PR #231, owned by someone else, is changing that file.
- Do not skip the test, mark it `xfail`, or raise timeouts to hide the failure.
- If the fix needs a change to `webhooks/retry.py`, stop and report back with status `needs_decision`.

Return:
- Status: one of done, in_progress, needs_decision, blocked, failed, declined.
- Cause: the cause you found, and the evidence that shows it.
- PR: the link to the open PR.
- Evidence: the exact command you ran and its output, including the pass count.
- Not done: anything left undone or not verified.
