Please fix the flaky test `test_refund_webhook_retries` in `tests/test_webhooks.py`. The repo is `~/code/payments`.

**What we know:**
- Since 2026-12-05, the test fails on CI about 1 run in 5.
- The error is: `AssertionError: expected 3 calls, got 2`.
- My guess, not verified: the test waits with a real `time.sleep`, so a slow CI machine misses a retry before the assertion runs. Confirm or disprove this before you fix anything. If the cause is something else, fix the real cause.

**Constraints:**
- Do not change the retry logic in `webhooks/retry.py`. PR #231, by another person, is changing that file, and we must not conflict with it. If the only correct fix needs a change there, stop and report back to me. Do not make the change.
- Do not skip the test, do not mark it `xfail`, and do not raise timeouts or sleep durations to hide the failure. The fix must make the test deterministic. For example, control time or wait for the retry calls explicitly.

**Done means both of these:**
1. `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally. The `--count` option comes from pytest-repeat. Install pytest-repeat if it is missing.
2. A PR with the fix is open against the main branch.

**Report back:**
- Status: done, or blocked and why.
- Cause: what actually made the test flaky, with evidence.
- The PR link.
- The exact command you ran and its output. The summary line is enough if all 50 runs pass.
- Anything you did not do, and the reason.
