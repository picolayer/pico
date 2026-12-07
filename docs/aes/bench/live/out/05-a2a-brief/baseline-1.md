Please fix a flaky test in the payments repo at `~/code/payments`.

**The problem**
`test_refund_webhook_retries` in `tests/test_webhooks.py` fails on CI about 1 run in 5. It started on 2026-12-05. The failure is:

```
AssertionError: expected 3 calls, got 2
```

**My guess (not verified)**
The test waits with a real `time.sleep`, so on slow CI machines it stops waiting before the third retry happens. Check this before you build on it. If the cause is something else, fix the real cause and tell me what it was.

**Constraints**
- Do not change the retry logic in `webhooks/retry.py`. PR #231, owned by someone else, is changing that file, and edits there will conflict with it. If the only correct fix needs a change in that file, stop and report back to me first.
- Do not skip the test, mark it `xfail`, or raise timeouts or sleep durations to hide the failure. The test must be reliable because it is deterministic, not because it waits longer.
- Open a PR for the fix. Do not push to main.

**Done when**
1. This command passes 50 of 50 locally (it uses pytest-repeat):
   ```
   pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50
   ```
2. A PR with the fix is open.

**Report back**
- Status: done, or not done and why.
- The cause you found, and whether it matched my guess.
- The PR link.
- The exact command you ran and the summary line of its output (for example, `50 passed in Xs`).
- Anything you did not do or could not verify.
