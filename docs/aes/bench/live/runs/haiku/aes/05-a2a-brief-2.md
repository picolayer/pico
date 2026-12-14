Task: Find and fix the flaky test test_refund_webhook_retries in tests/test_webhooks.py in the repo at ~/code/payments, then open a PR with the fix.

Goal: The test passes every time it runs, without changing the retry behavior it checks.

Done when:
1. `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 runs locally (pytest-repeat installed).
2. A PR with the fix is open, and you have its link.

Context:
- The test fails on CI about 1 run in 5, since 2026-12-05, with `AssertionError: expected 3 calls, got 2`.
- My guess, not verified: the test waits with real `time.sleep`, so a slow CI machine misses a retry. Check this first. Confirm or reject it with evidence.
- Another agent is changing the retry logic in webhooks/retry.py in PR #231. Do not edit webhooks/retry.py.

Constraints:
- Do not change webhooks/retry.py.
- Do not skip the test, mark it xfail, or raise timeouts to hide the failure. Fix the cause.
- Do not change any test other than test_refund_webhook_retries unless the fix requires it, and say why if you do.
- Do not commit to the main branch. Use a new branch.
- Do not share the user's email address in any external request.

Return, one field per line:
- Status: done, in_progress, needs_decision, blocked, failed, or declined.
- Cause: the confirmed root cause, with the evidence that shows it.
- PR: the link to the PR.
- Command: the exact command you ran for the 50-run check.
- Output: the output of that command.
- Not done: anything in the done criteria you did not finish, and why.
