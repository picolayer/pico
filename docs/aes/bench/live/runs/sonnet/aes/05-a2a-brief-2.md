Task: Fix the flaky test `test_refund_webhook_retries` in `tests/test_webhooks.py`.
Goal: The test passes every run on CI. It has failed about 1 run in 5 since 2026-12-05 with `AssertionError: expected 3 calls, got 2`.
Done when: `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally (needs pytest-repeat), and a PR with the fix is open.
Context: Repo is `~/code/payments`. My guess, not verified: the test waits with real `time.sleep`, so a slow CI machine misses a retry. Confirm or reject this guess before you change anything.
Constraints:
- Must not change the retry logic in `webhooks/retry.py`. PR #231, by someone else, is changing it.
- Must not skip the test, mark it `xfail`, or raise timeouts to hide the failure.
- Fix the cause in the test, for example by replacing the real sleep with a fake clock or a mock of the sleep call.
Return:
- Status: one of done, in_progress, needs_decision, blocked, failed, declined
- Cause: what you found, and whether my guess was right
- PR: link
- Command run: the exact command and its output
- Not done: anything you did not finish or could not verify
