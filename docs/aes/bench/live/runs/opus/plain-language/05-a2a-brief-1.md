# Fix the flaky test `test_refund_webhook_retries`

## Your goal

You must make the test reliable without hiding the failure. You are done when both of these are true:

1. This command passes 50 of 50 runs on your machine:
   ```
   pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50
   ```
   The `--count` flag comes from the pytest-repeat plugin. Install it if you need to.
2. You have opened a pull request (PR) with the fix.

## What we know

- **Repo:** `~/code/payments`
- **Test:** `test_refund_webhook_retries` in `tests/test_webhooks.py`
- **Symptom:** The test fails on CI (the automated build) about 1 run in 5. It has done this since 2026-12-05.
- **Error:** `AssertionError: expected 3 calls, got 2`

## My guess (not checked)

The test may wait with a real `time.sleep`. On a slow CI machine, the wait may end before the third retry happens. Treat this as a lead only. Find the real cause yourself.

The failures started on 2026-12-05. Check the git history around that date. A recent change to the test or nearby code may explain it.

## Rules

- **Do not change `webhooks/retry.py`.** PR #231 is changing the retry logic in that file, and someone else owns it. If the only real fix is in that file, stop and tell me. Do not edit it.
- **Do not hide the failure.** You must not skip the test, mark it `xfail`, or raise timeouts to make it pass.
- You may change the test and its fixtures. For example, you can replace real sleeps with a fake clock or a mocked `time.sleep`.

## What to send back

Please report these items:

1. **Status:** done, partly done, or blocked.
2. **Cause:** what made the test flaky, and how you confirmed it.
3. **PR link.**
4. **Test run:** the exact command you ran and its output. A summary line such as "50 passed" is enough.
5. **Anything not done:** and why.
