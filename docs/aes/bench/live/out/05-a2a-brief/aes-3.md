Task: Fix the flaky test `test_refund_webhook_retries` in `~/code/payments/tests/test_webhooks.py`.

Goal: Make the test pass reliably on CI by fixing the real cause, not by hiding the failure.

Done when: `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 runs locally, and a PR with the fix is open.

Context: The test has failed on CI in about 1 of 5 runs since 2026-12-05. The error is `AssertionError: expected 3 calls, got 2`. My guess, not verified: the test waits with a real `time.sleep`, so slow CI machines miss a retry. Confirm or reject this guess before you fix anything. The `--count` flag comes from the pytest-repeat plugin.

Constraints:
- Do not change the retry logic in `~/code/payments/webhooks/retry.py`. PR #231, owned by another developer, is changing that file.
- Do not skip the test, mark it `xfail`, or raise timeouts to hide the failure.
- Keep the fix in the test or its fixtures, unless the cause is clearly elsewhere outside `webhooks/retry.py`. If it is, stop and report.

Return:
- Status: one of done, in_progress, needs_decision, blocked, failed, declined.
- Cause: what made the test flaky, and the evidence for it.
- PR: the link to the open PR.
- Evidence: the exact command you ran and its full pass/fail summary output.
- Not done: anything you skipped or could not verify.
