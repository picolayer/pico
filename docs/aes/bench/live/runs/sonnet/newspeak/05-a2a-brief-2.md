Task: fix flaky test in ~/code/payments.

Test: test_refund_webhook_retries in tests/test_webhooks.py.
Fact: test unpasses on CI about 1 run in 5 since 2026-12-05. Error: AssertionError: expected 3 calls, got 2.
Guess, unproofed: test uses real time.sleep, so slow CI machines miss a retry. Proof cause first. Guess may be unright.

Rules:
- Do not change webhooks/retry.py. PR #231, by other worker, changes it.
- Do not skip test. Do not mark test xfail. Do not raise timeouts to hide fault.
- Fix cause, not sign. Good fix is timeful-unreliant test, for example fake clock in place of real sleep, if proof says so.

Done when both are true:
1. `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally (pytest-repeat).
2. PR with fix is open.

Report back:
- Status
- Cause, marked proofed or guess
- PR link
- Command you runned and its full output
- Anything not done
