Task: fix flakeful test. Repo: `~/code/payments`.

**Facts:**
- Test: `test_refund_webhook_retries` in `tests/test_webhooks.py`.
- Test unpasses on CI one run in five, since 2026-12-05.
- Error: `AssertionError: expected 3 calls, got 2`.

**Leadthink (unverified):** Test waits with real `time.sleep`. Slow CI machines miss one retry. Verify this. If cause is other, find true cause and report it.

**Forbidden:**
- Change no retry logic in `webhooks/retry.py`. PR #231 (other person) changes it now.
- Skip test: no. Mark `xfail`: no. Raise timeouts to hide unpass: no.

**Done when both are true:**
1. `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally. This needs pytest-repeat.
2. PR with fix is open.

**Report back:**
- Status: done or undone.
- Cause.
- PR link.
- Command runned, plus its output.
- All things undone, and why.
