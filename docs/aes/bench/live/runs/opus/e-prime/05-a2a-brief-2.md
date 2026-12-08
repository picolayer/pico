**Task: fix the flaky test `test_refund_webhook_retries` in `~/code/payments`**

**Background**
- The test lives in `tests/test_webhooks.py`.
- Since 2026-12-05 it has failed on CI in about 1 of every 5 runs, with this error: `AssertionError: expected 3 calls, got 2`.
- I have a guess but have not verified it. The test seems to wait with a real `time.sleep`, so slow CI machines may reach the assertion before the third retry fires. Confirm or rule out that cause before you change anything. If you find a different cause, fix that one and tell me what you found.

**Constraints**
- Do not change the retry logic in `webhooks/retry.py`. PR #231, which someone else owns, already modifies that file, and your edits would conflict with it. If you conclude the fix needs a change there, stop and report back without editing it.
- Do not skip the test, mark it xfail, or raise timeouts or sleep durations to hide the failure. The fix should make the test deterministic. For example, you could fake or mock the clock or sleep, or wait on the actual call count instead of on wall-clock time.

**Done when**
1. `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 runs locally. The `--count` flag comes from pytest-repeat, so install it if it's missing.
2. You have opened a PR that contains the fix.

**Report back with**
- Status: done, partly done, or blocked.
- Cause: what made the test flaky, and how you confirmed it.
- The PR link.
- The exact command you ran and its output, at minimum the pytest summary line.
- Anything you did not do or could not verify, and why.
