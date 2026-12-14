TASK: Fix flaky test.

REPO: ~/code/payments

PROBLEM: Test test_refund_webhook_retries in tests/test_webhooks.py fail on CI. About 1 run in 5. Since 2026-12-05. Error: AssertionError: expected 3 calls, got 2.

GUESS (unchecked): Test wait with real time.sleep. Slow CI machine miss retry. Check this first.

RULES:
- Do not change webhooks/retry.py. Other worker change it in PR #231. Not your task.
- Do not skip test. Do not mark xfail. Do not raise timeouts to hide problem.
- Fix cause. Make test stable.

DONE WHEN:
1. `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` pass 50 of 50 locally (pytest-repeat).
2. PR with fix is open.

RETURN TO LEAD:
- status (done or ungood)
- cause
- PR link
- command run and its output
- anything ungone
