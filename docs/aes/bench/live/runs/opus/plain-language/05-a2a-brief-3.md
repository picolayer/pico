# Task: fix the flaky test `test_refund_webhook_retries`

## Goal

You need to find out why one test fails at random on CI (continuous integration), fix the cause, and open a pull request (PR) with the fix.

## What we know

- **Repo:** `~/code/payments`
- **Test:** `test_refund_webhook_retries` in `tests/test_webhooks.py`
- **Failure:** It fails on CI in about 1 of every 5 runs. This started on 2026-12-05. The error is:
  `AssertionError: expected 3 calls, got 2`

## My guess (not verified)

I think the test waits with real `time.sleep`. Slow CI machines may then miss a retry before the test checks the call count. Please check this yourself. If the real cause is different, fix the real cause and tell me.

## Rules

You must not:

- Change the retry logic in `webhooks/retry.py`. Another person is changing that file in PR #231.
- Skip the test or mark it `xfail`.
- Raise timeouts or sleep times to hide the failure.

If the only real fix needs a change to `webhooks/retry.py`, stop. Report back to me before you change anything there.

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
- **Command and output:** the exact command you ran and its summary output
- **Not done:** anything you did not finish or could not check, and why
