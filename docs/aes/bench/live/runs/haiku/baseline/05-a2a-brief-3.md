Task: fix a flaky test in the payments repo.

**Repo:** `~/code/payments`
**Test:** `test_refund_webhook_retries` in `tests/test_webhooks.py`

**Symptom:** The test fails on CI about 1 run in 5 since 2026-12-05, with:
```
AssertionError: expected 3 calls, got 2
```

**Suspected cause (unverified):** The test appears to wait with real `time.sleep`, so slower CI machines may not finish the retry before the assertion runs. Confirm or rule this out before committing to it. Other causes are possible, such as shared state between tests, ordering, or timing in the mock setup.

**Constraints:**
- Do not change the retry logic in `webhooks/retry.py`. PR #231 (another person's work) is changing it, and edits here will conflict.
- Do not skip the test, mark it `xfail`, or increase timeouts to hide the failure. The fix must make the test deterministic, for example by controlling time or waiting on a condition instead of sleeping.
- Keep changes scoped to the test and any test helpers it needs.

**Done when all of these are true:**
1. `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally. This uses pytest-repeat. Run it and capture the output.
2. A PR containing the fix is open. Include the link.

**Report back with:**
- Status: done, or blocked and why
- Root cause, with evidence
- PR link
- The exact command you ran and its output (at least the summary line)
- Anything not done, and why
