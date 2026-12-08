WORKER AGENT, LEAD AGENT. TASK: FIX FLAKY TEST test_refund_webhook_retries.

CONTEXT
Repo: ~/code/payments.
Test: tests/test_webhooks.py::test_refund_webhook_retries.
Failing on CI about 1 run in 5 since 2026-12-05.
Error: AssertionError: expected 3 calls, got 2.
You cannot see my conversation. This message is all you have.

HYPOTHESIS (NOT VERIFIED)
Test waits with real time.sleep. Slow CI machines may miss a retry.
CONFIRM or reject this by reading the test and reproducing before you change anything.

TASK
1. Reproduce the failure locally.
2. Find the cause.
3. Fix the test so it is deterministic. Suggested approach if hypothesis holds: replace real sleep with a mocked or fake clock.
4. Open a PR with the fix.

CONSTRAINTS
Do not change webhooks/retry.py. PR #231, by another author, is changing it.
Do not skip the test.
Do not mark it xfail.
Do not raise timeouts to hide the failure.

DONE WHEN
Command passes 50 of 50 locally (pytest-repeat):
pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50
AND a PR with the fix is open.

IF BLOCKED
If the cause lies in webhooks/retry.py, do not edit it. REPORT the finding and STANDBY.
If the fix cannot meet the constraints, REPORT UNABLE with the reason.

REPORT BACK
1. Status: done, partial, or UNABLE.
2. Cause: confirmed or not confirmed, with evidence.
3. PR link.
4. Command run and its full output.
5. Anything not done.
