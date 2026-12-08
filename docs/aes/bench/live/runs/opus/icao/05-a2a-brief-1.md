WORKER, LEAD, FLAKY TEST FIX, REPO ~/code/payments.

**ITEM 1, TASK:**
- Test: `test_refund_webhook_retries` in `tests/test_webhooks.py`.
- Fault: fails on CI 1 run in 5 since 2026-12-05.
- Error: `AssertionError: expected 3 calls, got 2`.
- Lead hypothesis, NOT VERIFIED: the test waits with real `time.sleep`, so slow CI machines miss 1 retry. Confirm or reject this with evidence before you fix.
- Fix the cause in the test. Open a PR with the fix.

**ITEM 2, CONSTRAINTS:**
- NEGATIVE changes to retry logic in `webhooks/retry.py`. PR #231, another author, is changing it.
- NEGATIVE skip. NEGATIVE xfail. NEGATIVE raised timeouts to hide the failure.
- If the fix needs a change in `webhooks/retry.py`, STOP. REPORT UNABLE with the reason.

**ITEM 3, COMPLETION AND REPORT:**
- Done when both are true:
  - `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally. This needs pytest-repeat.
  - PR with the fix is open.
- REPORT these 5 items:
  1. Status: DONE or UNABLE.
  2. Cause: confirmed root cause, with evidence.
  3. PR link.
  4. Exact command run, with output.
  5. Anything not done, with the reason.

LEAD, OUT.
