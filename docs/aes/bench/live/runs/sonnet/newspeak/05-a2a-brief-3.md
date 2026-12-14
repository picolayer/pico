Task: fix flaky test. Doubleplusgood fix wanted.

Repo: ~/code/payments
Test: test_refund_webhook_retries in tests/test_webhooks.py
Fault: test fails on CI about 1 run in 5 since 2026-12-05. Error: AssertionError: expected 3 calls, got 2.

My guess, unproved: test waits with real time.sleep, so slow CI machines miss a retry. You check first. Find cause yourself, prove it, then fix. If guess is ungood, say so in report.

Do not:
- change webhooks/retry.py. PR #231 (other person) changes it.
- skip test, mark it xfail, or raise timeouts to hide fault.

Done when both are true:
1. `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally (pytest-repeat).
2. PR with fix is open.

Report back:
- status
- cause
- PR link
- command you runned, with its full output
- anything not done
