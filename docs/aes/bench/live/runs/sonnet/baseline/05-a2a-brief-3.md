Your task: find and fix the root cause of a flaky test in the repo at ~/code/payments, then open a PR with the fix.

**The problem**
`test_refund_webhook_retries` in `tests/test_webhooks.py` fails on CI about 1 run in 5, starting 2026-12-05. The error is:
`AssertionError: expected 3 calls, got 2`

**A hypothesis (unverified, so check it before relying on it)**
I suspect the test waits using real `time.sleep`, so slow CI machines miss a retry. It may be something else, such as a race, shared state between tests, or a change made around 2026-12-05. Look at the test, what it exercises, and recent git history to confirm the actual cause before fixing.

**Constraints**
- Do not change the retry logic in `webhooks/retry.py`. Another person's PR (#231) is modifying it, and edits there will conflict. If you conclude the real bug is in that file, stop and report that instead of editing it.
- Do not skip the test, mark it xfail, or increase timeouts or sleeps to mask the problem. The fix should make the test deterministic (for example, by controlling time with a fake clock or a mock instead of waiting on real time), not just more tolerant.

**Definition of done**
1. `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally (the `--count` option comes from pytest-repeat; install it if missing and tell me if you had to).
2. A PR with the fix is open.

**What to report back**
- Status: done, partially done, or blocked.
- Root cause: what you found, and whether it matched my hypothesis.
- PR link.
- The exact command you ran for verification and its output (the pass/fail summary at minimum).
- Anything you did not do or could not verify, including any other flaky tests or issues you noticed but left alone.
