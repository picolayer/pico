Your task: find and fix the root cause of a flaky test in the repo at ~/code/payments, and open a PR with the fix.

**The problem**
The test `test_refund_webhook_retries` in `tests/test_webhooks.py` fails on CI about 1 run in 5, starting around 2026-12-05. The failure is:
`AssertionError: expected 3 calls, got 2`

**A hypothesis (unverified)**
I suspect the test waits using real `time.sleep`, so slow CI machines miss a retry. Treat this as a lead, not a fact. Confirm or refute it by reading the test and the code under test, and by reproducing the failure. If the cause turns out to be something else, fix that instead. It's also worth checking what changed around 2026-12-05 (recent commits, dependency bumps, CI config).

**Constraints**
- Do not modify the retry logic in `webhooks/retry.py`. Another person's PR (#231) is changing it, and edits there will conflict.
- Do not skip the test, mark it `xfail`, or raise timeouts or wait durations to mask the flakiness. The fix should make the test deterministic (for example, by injecting or mocking the clock/sleep so no real waiting is involved), not just more tolerant.
- If you conclude the only real fix requires changing `webhooks/retry.py`, stop and report that instead of making the change.

**Definition of done**
1. `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally (uses pytest-repeat; install it if it's missing).
2. A PR with the fix is open.

**What to report back**
- Status (done, partially done, or blocked)
- Root cause, stating whether my time.sleep hypothesis was right or wrong, and how you verified it
- The PR link
- The exact command you ran and its output (the pass/fail summary for the 50 runs)
- Anything you did not do or could not verify
