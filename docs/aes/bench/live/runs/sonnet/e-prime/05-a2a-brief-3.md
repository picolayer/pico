Task: fix the flaky test `test_refund_webhook_retries` in the repo at ~/code/payments.

Context
- The test lives in `tests/test_webhooks.py`.
- On CI it has failed about 1 run in 5 since 2026-12-05, with `AssertionError: expected 3 calls, got 2`.
- I have not verified the cause. My guess: the test waits with real `time.sleep`, so slow CI machines miss a retry. Read the test and reproduce the failure before you change anything. If the evidence points elsewhere, follow the evidence and tell me.

Constraints
- Do not edit `webhooks/retry.py`. Someone else's PR #231 changes that file, and your edits would conflict. If you conclude the fix requires a change there, stop and report instead of making it.
- Do not skip the test, mark it xfail, or raise timeouts to hide the failure. Fix the source of the nondeterminism. For example, replace real sleeping with a patched sleep or a fake clock in the test.

Done when both of these hold
1. `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally (the `--count` flag comes from pytest-repeat).
2. A PR with the fix stands open.

Report back
- Status
- Root cause, and whether my sleep guess held up
- PR link
- The exact command you ran and its output
- Anything you did not do or could not verify
