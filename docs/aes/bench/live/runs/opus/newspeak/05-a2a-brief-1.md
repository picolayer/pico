Worker, hear task.

**Task:** Fix unsteadyful test. Make test steadyful. Open PR.

**Facts:**
- Repo: `~/code/payments`
- Test: `test_refund_webhook_retries` in `tests/test_webhooks.py`
- Test fails on CI one run in five, since 2026-12-05.
- Failtext: `AssertionError: expected 3 calls, got 2`

**Leadguess (unproved):** Test waits with real `time.sleep`. Slowful CI machines miss one retry. Prove or unprove this guess. Find true cause before you change code.

**Forbidden:**
- Change no code in `webhooks/retry.py`. PR #231 (other worker) is changing retry logic. Your change touches test side only.
- Skip test: forbidden. Mark xfail: forbidden. Raise timeouts to hide fail: forbidden. Fix cause, not symptom.

**Donecheck:** Task is done when both are true:
1. This command passes 50 of 50 locally (needs pytest-repeat):
   `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50`
2. PR with fix is open.

**Report back:**
- Status: done or undone
- Cause: what maked test fail
- PR link
- Command you runned, with its output
- Anything undone, and why

If true cause lies in `webhooks/retry.py`, change nothing there. Stop and report cause.
