TASK: fixflaky test. Repo: ~/code/payments.

TEST: test_refund_webhook_retries, in tests/test_webhooks.py.

FAIL: CI, about 1 run in 5, since 2026-12-05. Error: AssertionError: expected 3 calls, got 2.

LEAD THINKS CAUSE: test uses real time.sleep. Slow CI machine miss retry. UNVERIFIED. Check first.

DO NOT:
- Change webhooks/retry.py. Other person changing it in PR #231. Not your work.
- Skip test. Mark xfail. Raise timeouts to hide fail.

DO:
- Find real cause.
- Fix it so test no longer depend on real time.

DONE WHEN:
- `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` pass 50 of 50 local (pytest-repeat).
- PR with fix open.

RETURN:
- Status.
- Cause.
- PR link.
- Command run and its output.
- Anything not done.
