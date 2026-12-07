Fix the flaky test `test_refund_webhook_retries` in `~/code/payments`, then open a PR with the fix.

**The problem**
- Test: `test_refund_webhook_retries` in `tests/test_webhooks.py`.
- It has failed on CI about 1 run in 5 since 2026-12-05.
- The error is: `AssertionError: expected 3 calls, got 2`.

**My guess (not verified)**
I think the test waits with a real `time.sleep`. On a slow CI machine, the wait ends before the third retry happens. Check this guess before you act on it. Also look at what changed in the repo around 2026-12-05, because that change may be the real cause. If you find a different cause, fix that cause instead.

**Rules**
- Do not change the retry logic in `webhooks/retry.py`. Someone else is changing that logic in PR #231, and your change would conflict with theirs. If the only correct fix is in `retry.py`, stop and tell me. Do not edit the file.
- Do not hide the flakiness. Do not skip the test, mark it `xfail`, or raise timeouts or sleep durations. The fix must make the test deterministic. For example, the test could control time or wait for the retry calls directly, instead of waiting for wall-clock time.
- Keep your changes small and limited to this test and its fixtures or helpers.

**Done when both are true**
1. This command passes 50 of 50 runs on your machine:
   ```
   pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50
   ```
   The `--count` flag comes from pytest-repeat. Install pytest-repeat if it is missing.
2. A PR with the fix is open against the main branch.

**Report back**
- Status: done, partly done, or blocked.
- Cause: what made the test flaky, and how you confirmed it.
- PR link.
- The exact command you ran and its output, at least the final summary line.
- Anything you did not do, and why.
