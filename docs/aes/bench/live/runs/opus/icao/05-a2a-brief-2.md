WORKER, LEAD. TASK: FIX FLAKY TEST test_refund_webhook_retries.

SITUATION
- Repo: ~/code/payments. Test: test_refund_webhook_retries in tests/test_webhooks.py.
- Fails on CI about 1 run in 5, since 2026-12-05. Error: `AssertionError: expected 3 calls, got 2`.
- Lead hypothesis, NOT VERIFIED: test waits with real time.sleep, so slow CI machines miss 1 retry. Confirm or reject this before you fix.

CONSTRAINTS
- DO NOT modify webhooks/retry.py. PR #231 (other author) is changing the retry logic.
- DO NOT skip the test, mark it xfail, or raise timeouts to hide the failure.
- If the fix requires a change to webhooks/retry.py, report UNABLE with the reason and STOP.

DONE WHEN
- `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally. This requires pytest-repeat.
- A PR with the fix is open.

REPORT
- Status, PR link, and any items not done, with the reason for each.
- Cause, marked CONFIRMED or SUSPECTED, with the evidence.
- The exact command you ran and its output, including the pass count.
