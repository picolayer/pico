Fix the flaky test `test_refund_webhook_retries` in `tests/test_webhooks.py`, in the repo at ~/code/payments.

**Background**
The test has failed on CI in about 1 run in 5 since 2026-12-05, with `AssertionError: expected 3 calls, got 2`. I have not verified the cause. My guess: the test waits with real `time.sleep`, so slow CI machines miss a retry. Read the test and reproduce the failure before you change anything. If the evidence points elsewhere, follow the evidence and tell me.

**Constraints**
- Do not change the retry logic in `webhooks/retry.py`. Another person's PR #231 changes that file, and your edits there would conflict.
- Do not skip the test, mark it xfail, or raise timeouts to hide the failure. Fix the cause. If my guess holds, one option: patch the sleep or use a fake clock so the test runs deterministically.

**Done when**
- `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally (this uses pytest-repeat), and
- you have opened a PR with the fix.

**Report back**
- Status: done, partly done, or blocked
- The cause you found
- The PR link
- The exact command you ran and its output
- Anything you did not do or could not verify
