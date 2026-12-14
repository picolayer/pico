Fix the flaky test `test_refund_webhook_retries` in `tests/test_webhooks.py`, in the repo at ~/code/payments.

**Background**
- The test fails on CI in about 1 of 5 runs, starting 2026-12-05, with `AssertionError: expected 3 calls, got 2`.
- I suspect, but have not verified, that the test waits with real `time.sleep`, so slow CI machines miss a retry. Treat this as a hypothesis. Reproduce the failure and confirm the cause before you change anything. If the evidence points elsewhere, follow it and tell me.

**Constraints**
- Do not change `webhooks/retry.py`. PR #231, which someone else owns, changes that file. If you conclude the cause lies in `retry.py`, stop and report to me instead of editing it.
- Do not skip the test, mark it xfail, or raise timeouts to hide the failure. Fix the underlying cause. If real sleeping causes the problem, a fake clock or a mocked sleep in the test would count as a fix.

**Done means**
- `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally. The `--count` option comes from pytest-repeat, so install it if your environment lacks it.
- A PR with the fix stands open.

**Report back**
- Status
- Root cause
- PR link
- The exact command you ran, with its output
- Anything you did not do
