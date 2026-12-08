I need you to fix a flaky test in the payments repo at `~/code/payments`, and open a PR with the fix.

The test is `test_refund_webhook_retries` in `tests/test_webhooks.py`. Since 2026-12-05 it has failed on CI about one run in five, always with `AssertionError: expected 3 calls, got 2`. My guess at the cause is unconfirmed. I think the test waits on retries with a real `time.sleep`, and slow CI machines miss one. Treat that as a lead to check, not a conclusion. If you find a different cause, go with what you find. The failures started recently, so it may help to look at what changed around that date.

The fix has to make the test deterministic. Some things are off-limits:
- Don't skip the test, mark it xfail, or raise timeouts or sleep durations to hide the failure.
- Don't touch the retry logic in `webhooks/retry.py`. PR #231 from another author is changing it, and your edits would collide. If you conclude the real bug is in that file, stop and tell me rather than editing it. In that case, describe what you'd change and why.

You're done when this passes 50 of 50 locally (it uses pytest-repeat) and the PR is open:

```
pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50
```

When you report back, include:
- Status: done, partly done, or blocked.
- The cause you found. Say whether you confirmed it, for example by reproducing the failure before the fix, or whether you inferred it from reading the code.
- The PR link.
- The exact command you ran and its output, or at least the pass/fail summary line.
- Anything you didn't do or couldn't verify, and why.
