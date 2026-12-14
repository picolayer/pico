Task: Find and fix the flaky test test_refund_webhook_retries in tests/test_webhooks.py in the repo at ~/code/payments, then open a PR with the fix.

Goal: The test passes every time it runs, without changing the retry behavior it checks.

Done when:
1. `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 runs locally (requires pytest-repeat). Run it and paste the output.
2. A PR with the fix is open, and you have its link.

Context:
- The test fails on CI about 1 run in 5 since 2026-12-05, with `AssertionError: expected 3 calls, got 2`.
- My guess, not verified: the test waits using real `time.sleep`, so a slow CI machine can miss a retry. Check this first. Confirm or reject it with evidence.
- Someone else is changing webhooks/retry.py in PR #231 (https://github.com/amplified-industries/payments/pull/231 if that is the correct remote; verify the remote first). Do not edit webhooks/retry.py.

Constraints:
- Do not edit webhooks/retry.py.
- Do not skip the test, mark it xfail, or raise timeouts to hide the failure.
- Do not change what the test asserts about retry count. Fix how it waits or synchronizes instead.
- If the fix needs a change outside tests/test_webhooks.py, stop and report it as needs_decision.

Return, one field per line:
- Status: done, in_progress, needs_decision, blocked, failed, or declined.
- Cause: the root cause, with file and line numbers, and how you verified it.
- PR: the link.
- Command: the exact pytest command you ran.
- Output: the pass/fail summary from that run.
- Not done: anything left undone.
