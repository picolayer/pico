Task: Fix the flaky test `test_refund_webhook_retries` in `tests/test_webhooks.py`, in the repo at `~/code/payments`.

Goal: The test passes on every CI run. It now fails about 1 run in 5, since 2026-12-05, with `AssertionError: expected 3 calls, got 2`.

Done when:
- `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally (needs pytest-repeat).
- A PR with the fix is open.

Context:
- My guess, not verified: the test waits with real `time.sleep`, so a slow CI machine misses a retry. Check this first. Reproduce the failure before you change anything, and fix the real cause if it differs.
- A likely fix is to replace the real sleeps with a fake clock or a mocked sleep, so the test does not depend on machine speed.

Constraints:
- Do not change `webhooks/retry.py`. PR #231, by someone else, is changing it.
- Do not skip the test, mark it `xfail`, or raise timeouts to hide the failure.
- If the real cause is in `webhooks/retry.py`, stop and report it. Do not fix it.

Return: a report with these fields.
- Task
- Status: one of done, in_progress, needs_decision, blocked, failed, declined
- Result: the cause, and the PR link
- Evidence: the exact command you ran and its output
- Not done: anything left undone
- Next
