Worker task: fix flaky test.

Repo: ~/code/payments
Test: test_refund_webhook_retries in tests/test_webhooks.py

Facts:
- Test unpasses on CI about 1 run in 5, since 2026-12-05.
- Error: AssertionError: expected 3 calls, got 2.
- Cause guess, unproved: test waits with real time.sleep, so slowful CI machines miss a retry. Prove cause first. Guess may be unright.

Rules:
- Doubleplusungood: change webhooks/retry.py. PR #231 (other person) changes it.
- Doubleplusungood: skip test, mark xfail, raise timeouts. These hide the fault, not fix it.
- Fix the test or its wait. If guess is right, unuse real time (fake clock or mocked sleep).

Done when both are true:
1. `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally (pytest-repeat).
2. PR with fix is open.

Report back:
- Status
- Cause
- PR link
- Command you runned and its full output
- Anything undone
