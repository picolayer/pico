Task: Find and fix the flaky test `test_refund_webhook_retries` in `tests/test_webhooks.py` in the repo at `~/code/payments`, then open a PR with the fix.

Goal: The test passes every time it runs, without changing the behavior it checks.

Background:
- The test fails on CI about 1 run in 5 since 2026-12-05, with `AssertionError: expected 3 calls, got 2`.
- My guess, not verified: the test waits with real `time.sleep`, so a slow CI machine misses a retry. Check this first, but confirm it with evidence before you rely on it.
- Someone else owns PR #231, which changes the retry logic in `webhooks/retry.py`. Do not edit that file.

Constraints:
- Do not edit `webhooks/retry.py`.
- Do not skip the test, mark it `xfail`, or raise timeouts to hide the failure.
- Do not weaken the assertion. It must still check for 3 calls.
- Do not share the user's email address in any external request.

Steps:
1. Read `tests/test_webhooks.py` around `test_refund_webhook_retries` and note every `time.sleep` or timing dependency.
2. Read `webhooks/retry.py` to learn the retry schedule. Do not edit it.
3. Replace real sleeps with a controllable clock or mocked time, so the test does not depend on machine speed.
4. Run `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` and record the full output. It must show 50 passed.
5. Open a PR with the fix. Include the PR link in your report.

Done when:
- The command in step 4 passes 50 of 50 locally with pytest-repeat.
- A PR with the fix is open.

Return:
- Status: one of done, in_progress, needs_decision, blocked, failed, declined.
- Cause: what made the test flaky, with the evidence for it. Mark it as a guess if unverified.
- PR: link.
- Command run and its output.
- Not done: anything left undone, and why.
