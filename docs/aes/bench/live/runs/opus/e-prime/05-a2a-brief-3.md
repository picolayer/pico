**Task: fix the flaky test `test_refund_webhook_retries` in ~/code/payments**

**Background**
The test `test_refund_webhook_retries` in `tests/test_webhooks.py` started failing on CI about 1 run in 5 on 2026-12-05. It fails with this error:

```
AssertionError: expected 3 calls, got 2
```

I have a guess that I haven't checked: the test waits with a real `time.sleep`, so a slow CI machine misses one retry before the assertion runs. Treat this as a lead, not a fact. Confirm or rule it out before you build a fix on it. If you find a different cause, follow the evidence.

**Constraints**
- Leave `webhooks/retry.py` unchanged. Someone else has PR #231 open that changes the retry logic, and an edit from you would collide with it. If the fix seems to require a change there, stop and tell me instead of making it.
- Don't hide the flakiness. That means no skip, no xfail, and no raised timeouts or longer sleeps that only make the failure rarer. I want a fix that removes the dependence on timing, for example by controlling the clock or the sleep in the test.

**Done when**
1. This command passes 50 of 50 runs locally:
   ```
   pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50
   ```
   The `--count` flag comes from pytest-repeat. Install it if it's missing.
2. You've opened a PR with the fix.

**What to send back**
- Status: done, partly done, or blocked.
- The cause you found, and the evidence for it. Say whether my sleep guess held up.
- A link to the PR.
- The exact command you ran and its output (at minimum the summary line showing pass/fail counts).
- Anything you didn't finish or couldn't verify, and why.
