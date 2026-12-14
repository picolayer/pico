You are taking over a flaky test in the payments repo at `~/code/payments`.

**Task:** Find and fix the cause of the flakiness in `test_refund_webhook_retries` in `tests/test_webhooks.py`.

**Symptom:** Since 2026-12-05, this test fails on CI about 1 run in 5 with `AssertionError: expected 3 calls, got 2`.

**Working hypothesis (unverified):** The test waits using real `time.sleep`, so on slow CI machines the retry may not have happened before the assertion runs. Confirm or disprove this before relying on it. If it's wrong, follow the evidence.

**Constraints:**
- Do not modify `webhooks/retry.py`. Another person's PR (#231) is changing that file, and edits there will conflict. If you think the bug is in the retry logic itself, stop and report that instead of changing it.
- Do not skip the test, mark it `xfail`, or increase timeouts or sleep durations to hide the failure. The fix must make the test deterministic or correctly synchronized.
- Keep changes scoped to the test and any test helpers it needs.

**Suggested approach (adjust as needed):** Replace fixed sleeps with waiting on the actual condition (for example, polling until the expected call count is reached, with a bounded deadline), or control time with a fake or injected clock. Explain which you chose and why.

**Done when all of these are true:**
1. `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally (uses pytest-repeat).
2. A PR containing the fix is open against the repo.

**Report back with:**
- Status: done, or blocked/partial
- Root cause, with the evidence you used to establish it
- PR link
- The exact command you ran and its output (at least the summary line)
- Anything not done, and why
