WORKER, FROM LEAD, FLAKY TEST FIX, REPO ~/code/payments

1. TASK
- Test: `test_refund_webhook_retries` in `tests/test_webhooks.py`.
- Fails on CI in about 1 of 5 runs (20 %) since 2026-12-05.
- Error: `AssertionError: expected 3 calls, got 2`.
- Lead hypothesis, NOT VERIFIED: the test waits with real `time.sleep`, so slow CI machines miss one retry. Confirm or reject this before you fix. If the cause is different, fix the actual cause.
- Fix the test so it is deterministic. Preferred method: control time in the test, for example by mocking sleep or the clock. Do not depend on wall-clock timing.

2. CONSTRAINTS
- Do NOT modify `webhooks/retry.py`. PR #231, from another author, is changing it. If the fix needs a change in that file, STOP and report. Do not open a PR in that case.
- Do NOT skip the test, mark it xfail, or raise timeouts or sleep durations to hide the failure.
- The task is complete only when both conditions are met:
  - `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally. This needs pytest-repeat. Install it if it is missing.
  - A PR with the fix is open.

3. REPORT, in this order
- STATUS: DONE, PARTIAL, or UNABLE.
- CAUSE: root cause in 1 to 3 lines, with evidence, and whether the lead hypothesis was correct.
- PR: link.
- COMMAND: the exact command you ran, and its output summary line, for example `50 passed in X s`.
- NOT DONE: every item not completed, and the reason for each.

Acknowledge with WILCO or UNABLE.
