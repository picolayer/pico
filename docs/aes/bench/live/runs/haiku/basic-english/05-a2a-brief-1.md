You are working in the code folder ~/code/payments. You cannot see the talk that set this job, so everything you need is here.

**The problem:** The test test_refund_webhook_retries, in tests/test_webhooks.py, goes wrong about 1 time in 5 on the CI machine. This has happened since 2026-12-05. The error is:

AssertionError: expected 3 calls, got 2

**My idea (not yet checked):** The test waits for a retry with real time (time.sleep). On slow CI machines the retry may come too late, so the test sees only 2 calls. This may be wrong. Test this idea first. If you see another reason, say so.

**Rules. You have to keep all of these:**

1. Do not change the retry logic in webhooks/retry.py. Another person is changing that file in PR #231. Changes there would make a clash for them.
2. Do not skip the test. Do not mark it as expected to fail (xfail). Do not make the timeouts longer just to cover up the problem.
3. Make the test right in a true way. For example, use a fake clock, or wait for the right number of calls instead of sleeping for a set time.

**The job is ready when both of these are true:**

- In ~/code/payments, the command `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` gets 50 of 50 passes. (This uses pytest-repeat.)
- A PR with the fix is up on the code site. Do not merge it.

If you cannot get 50 of 50, do not make a PR with a trick to get past the test. Say so and send back what you found.

**Send back to me:**

- Status: ready, or not ready
- Reason for the flaky test, and the proof for it
- The PR link
- The exact command you did, and its output (the full output, or at least the last 30 lines and the count line)
- Anything not done, and why
