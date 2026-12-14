TASK: Fix flaky test. One test only.

REPO: ~/code/payments

TEST: test_refund_webhook_retries, in tests/test_webhooks.py.

FAIL: On CI, about 1 run in 5. Since 2026-12-05. Error: AssertionError: expected 3 calls, got 2.

THINK-CAUSE (not checked): Test uses real time.sleep. Slow CI machine may miss a retry. Check this first. Maybe wrong.

DO NOT:
- Change webhooks/retry.py. Other person changes it in PR #231. Leave it alone.
- Skip test. Do not mark xfail.
- Raise timeouts to hide fail.

DO:
- Find cause. Fix test so it stops failing. Keep fix small.
- Open PR with fix.

DONE WHEN:
1. `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally (pytest-repeat).
2. PR with fix is open.

RETURN:
- Status: done or not.
- Cause.
- PR link.
- Command run, and its output.
- Anything not done.
