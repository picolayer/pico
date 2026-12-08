**Task: make the test test_refund_webhook_retries come through with no errors every time**

**Place:** repo `~/code/payments`, test in `tests/test_webhooks.py`.

**What we have seen:**
- From 2026-12-05, this test has an error on CI in about 1 run of 5:
  `AssertionError: expected 3 calls, got 2`
- My guess, not tested: the test makes use of a real `time.sleep`, so on slow CI machines one retry does not come in time. Take this only as a starting point. See if it is true before you make a change.

**Rules:**
- Make no change to `webhooks/retry.py`. Another person is changing the retry logic there in PR #231.
- Do not skip the test. Do not put `xfail` on it. Do not make timeouts longer to keep the error out of view. The fix has to take away the true cause.

**It is done when:**
1. This command gives 50 passes of 50 on your machine (it needs pytest-repeat):
   `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50`
2. A PR with the fix is open.

**Send back:**
- Status: done, or not done.
- The cause: what you saw, and how you got to it.
- The PR link.
- The command you ran, and its output.
- Any part not done, and the reason.
