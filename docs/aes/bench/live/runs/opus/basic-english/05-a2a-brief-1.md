**Work for you:** in the repo ~/code/payments, get the test `test_refund_webhook_retries` (in tests/test_webhooks.py) to give the same answer every time.

**Facts:**
- From 2026-12-05, on CI, this test gives an error about 1 time in 5: `AssertionError: expected 3 calls, got 2`.
- My thought, which I have not tested: the test has a true `time.sleep` in it, so on slow CI machines one retry does not come in time. See if this is the true cause. Do not take it as certain.

**Limits:**
- Make no changes to webhooks/retry.py. Some other person is making changes to the retry logic in that file in PR #231. If the only right answer is a change in that file, do not go on. Send me word.
- Do not take the test out, do not put `xfail` on it, and do not make timeouts longer to keep the trouble out of view. The change has to be to the true cause.

**Complete when both of these are true:**
1. This command goes through 50 times out of 50 with no error on your machine (it needs pytest-repeat):
   `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50`
2. A PR with your change is open.

**Send back to me:**
- Status: complete, or not complete.
- The cause you saw, and how you made certain of it.
- The URL of the PR.
- The command you gave and its output.
- Any part of the work you did not do, and the reason.
