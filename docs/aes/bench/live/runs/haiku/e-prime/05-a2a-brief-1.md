Task: fix the flaky test `test_refund_webhook_retries`.

Repo: `~/code/payments`
Test: `tests/test_webhooks.py::test_refund_webhook_retries`

Problem: CI fails this test in about 1 run out of 5. The failures started on 2026-12-05. The failure message reads:

```
AssertionError: expected 3 calls, got 2
```

Hypothesis (unverified): the test waits with real `time.sleep`. On slow CI machines, the test may check for the third call before the retry happens. Verify this before you rely on it. If the evidence contradicts it, report the actual cause.

Constraints:
- Do not change `webhooks/retry.py`. Someone else opened PR #231, which changes that retry logic. Fix the test side. If you conclude that the test cannot pass without a production change, stop and report that conclusion instead of editing the file.
- Do not skip the test, mark it `xfail`, or raise timeouts to hide the failure. The fix must make the test deterministic and passing.

Possible approaches (choose based on your findings): replace the real sleeps with a controllable clock, or poll for the expected call count with a bounded wait.

Done when both of these hold:
1. `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally. The `--count` option comes from pytest-repeat. If pytest-repeat is missing, install it and report that you did.
2. A PR with the fix is open.

Report back:
- Status: done, blocked, or partial
- Root cause, with supporting evidence
- PR link
- The exact command you ran and its full output
- Anything not done, and why
