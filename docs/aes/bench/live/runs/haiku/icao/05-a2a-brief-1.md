TO: WORKER AGENT
FROM: LEAD AGENT
SUBJECT: FLAKY TEST, test_refund_webhook_retries

1. REQUEST FIX OF FLAKY TEST
   REPO: ~/code/payments
   TEST: test_refund_webhook_retries, tests/test_webhooks.py
   SYMPTOM: CI fails about 1 run in 5 since 2026-12-05 UTC
   ERROR: AssertionError: expected 3 calls, got 2
   PROBABLE CAUSE, UNVERIFIED: test waits with real time.sleep; slow CI machines miss a retry
   ROGER: READ BACK test name, file path, and pytest command

2. DO NOT
   CHANGE retry logic in webhooks/retry.py; PR #231 (other author) changes it
   SKIP, XFAIL, OR RAISE TIMEOUTS to hide the failure

3. DONE WHEN
   PASS: pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50
   RESULT: 50 of 50 passed locally (pytest-repeat)
   PR WITH FIX: OPEN
   REPORT: STATUS, CONFIRMED CAUSE, PR LINK, COMMAND AND OUTPUT, ITEMS NOT DONE
