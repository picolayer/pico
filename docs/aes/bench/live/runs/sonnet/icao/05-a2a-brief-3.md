WORKER AGENT, LEAD AGENT. TASK: FIX FLAKY TEST test_refund_webhook_retries.

CONTEXT
Repo: ~/code/payments.
Test: tests/test_webhooks.py::test_refund_webhook_retries.
Failing on CI about 1 run in 5 since 2026-12-05.
Error: AssertionError: expected 3 calls, got 2.
You cannot see my conversation. This message is all you have.

HYPOTHESIS, NOT VERIFIED
Test waits with real time.sleep. Slow CI machines miss a retry.
CONFIRM or disprove by reading the test and reproducing before you change anything.

TASK
1. Reproduce the failure locally.
2. Find the root cause.
3. Fix the test so it is deterministic. For example, replace real sleeps with a fake clock or patched sleep.
4. Open a PR with the fix.

CONSTRAINTS
Do not change webhooks/retry.py. PR #231, by another author, is changing it.
Do not skip the test.
Do not mark it xfail.
Do not raise timeouts to hide the failure.
If the root cause is in webhooks/retry.py, do not fix it. STANDBY and REPORT to me.

DONE WHEN
`pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally (pytest-repeat).
PR with the fix is open.

REPORT BACK
1. Status: done, or blocked.
2. Cause: confirmed or not, with evidence.
3. PR link.
4. Command run, with its output.
5. Anything not done.
