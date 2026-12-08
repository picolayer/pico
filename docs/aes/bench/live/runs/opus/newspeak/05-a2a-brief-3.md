**Task: test_refund_webhook_retries unflaky make. Fix PR open.**

**Facts:**
- Repo: `~/code/payments`
- Test: `test_refund_webhook_retries` in `tests/test_webhooks.py`
- CI failrate: 1 run in 5. Start: 2026-12-05.
- Failtext: `AssertionError: expected 3 calls, got 2`

**Guess (unverified):** Test waits with real `time.sleep`. Slow CI machines miss one retry. Verify this first. If cause is other, fix true cause and report it.

**Forbidden:**
- No change to `webhooks/retry.py`. PR #231 (other person) changes it.
- No skip. No xfail. No timeout raise. No hiding.

**Done:**
1. `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally. It needs pytest-repeat.
2. PR with fix is open.

**Report back:**
- Status: done or undone
- Cause: true cause, verified
- PR link
- Command runned, with its output
- Undone things, and why
