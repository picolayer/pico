# Fix the flaky test `test_refund_webhook_retries`

## Goal

Make `test_refund_webhook_retries` pass every time, then open a pull request (PR) with the fix.

## What we know

- **Repo:** `~/code/payments`
- **Test:** `test_refund_webhook_retries` in `tests/test_webhooks.py`
- **Failure:** The test fails on CI (the automated test runs) about 1 run in 5. It started on 2026-12-05. The error is:
  ```
  AssertionError: expected 3 calls, got 2
  ```

## My guess (not verified)

I think the test waits with real `time.sleep`. On slow CI machines, the test may check the call count before the third retry happens.

Check this guess before you act on it. If the cause is something else, fix the real cause and tell me what it was.

## Rules

- **Do not change `webhooks/retry.py`.** Someone else is changing the retry logic in PR #231. If you think the fix must go there, stop and tell me. Do not edit the file.
- **Do not hide the failure.** Do not skip the test. Do not mark it `xfail`. Do not raise timeouts.

## When you are done

The task is done when both of these are true:

1. This command passes 50 of 50 runs on your machine. It uses the pytest-repeat plugin.
   ```
   pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50
   ```
2. A PR with the fix is open.

## What to send back

- **Status:** done, partly done, or blocked
- **Cause:** what made the test flaky, and how you confirmed it
- **PR link**
- **Command and output:** the exact command you ran and its output, including the pass count
- **Not done:** anything you did not finish, and why
