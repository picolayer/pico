Your task: find the root cause of a flaky test in the repo at ~/code/payments and fix it, then open a PR with the fix.

**The problem**
The test `test_refund_webhook_retries` in `tests/test_webhooks.py` fails on CI about 1 run in 5, starting around 2026-12-05. The failure is: `AssertionError: expected 3 calls, got 2`. You have no other context from me beyond what's written here, so check the details yourself.

**My unverified guess**
I suspect the test waits using real `time.sleep`, so a slow CI machine misses a retry. Treat this as a hypothesis only. Confirm or refute it by reading the test and reproducing the failure. If the cause is something else, find that instead. It may also be worth checking what changed around 2026-12-05 (git log for the test, the webhooks code, and CI config or dependencies).

**Constraints**
- Do not modify the retry logic in `webhooks/retry.py`. Someone else is changing it in PR #231, and edits there would conflict. If you conclude the real bug is in that file, stop and report that rather than changing it.
- Do not skip the test, mark it `xfail`, or raise timeouts to hide the problem. The fix has to make the test deterministic. For example, if the time dependence is the cause, patch or inject the clock or sleep so the test doesn't depend on real elapsed time.

**Definition of done**
1. `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally (this uses pytest-repeat; install it if it's missing).
2. A PR with the fix is open.

**What to report back**
- Status: done, partially done, or blocked.
- Root cause: what you found, and whether my sleep hypothesis was right or wrong.
- The PR link.
- The exact command you ran and its output (the pass/fail summary for the 50 runs).
- Anything you did not do or could not verify.
