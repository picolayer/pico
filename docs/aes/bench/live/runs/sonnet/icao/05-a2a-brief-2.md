WORKER AGENT, LEAD AGENT. TASK: FIX FLAKY TEST test_refund_webhook_retries.

CONTEXT
Repo: ~/code/payments.
Test: tests/test_webhooks.py, test_refund_webhook_retries.
CI failure rate: about 1 run in 5, since 2026-12-05.
Error: AssertionError: expected 3 calls, got 2.
You cannot see my conversation. All facts are in this message.

HYPOTHESIS (NOT VERIFIED)
The test waits with real time.sleep. Slow CI machines may miss a retry.
CONFIRM or disprove this before you fix.

TASK
1. Reproduce the failure locally.
2. Find the cause.
3. Fix the test.
4. Open a PR with the fix.

CONSTRAINTS
Do not change webhooks/retry.py. PR #231, by another author, is changing it.
Do not skip the test.
Do not mark the test xfail.
Do not raise timeouts to hide the failure.

DONE WHEN
This command passes 50 of 50 locally (pytest-repeat):
pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50
AND a PR with the fix is open.

REPORT BACK
1. Status.
2. Cause: state whether the hypothesis was CONFIRMED or NEGATIVE.
3. PR link.
4. Command run, with its output.
5. Anything not done.

If the cause lies in webhooks/retry.py, do not edit it. STANDBY and REPORT to me with the finding.
