Task: Fix the flaky test `test_refund_webhook_retries` in `tests/test_webhooks.py`, in the repo at `~/code/payments`.

Goal: Make the test pass reliably on CI. It fails about 1 run in 5 since 2026-12-05 with `AssertionError: expected 3 calls, got 2`.

Done when:
- `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally (needs pytest-repeat).
- A PR with the fix is open.

Context:
- Guess, not verified: the test waits with real `time.sleep`, so slow CI machines miss a retry. Check this first. If the cause is different, fix the real cause and report it.
- Make the test deterministic, for example by replacing real sleeps with a fake clock or a mocked sleep.

Constraints:
- Do not change the retry logic in `webhooks/retry.py`. PR #231, by someone else, is changing it.
- Do not skip the test, mark it `xfail`, or raise timeouts to hide the failure.

Return:
- Status: one of done, in_progress, needs_decision, blocked, failed, declined
- Cause: what made the test flaky, and how you confirmed it
- PR: link
- Evidence: the exact command you ran and its full output
- Not done: anything you left undone or could not verify
