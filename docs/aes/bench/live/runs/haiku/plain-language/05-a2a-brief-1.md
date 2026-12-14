# Task: Fix the flaky test `test_refund_webhook_retries`

## Goal

Make `test_refund_webhook_retries` pass every time. Then open a pull request (PR) with the fix.

## Background

- **Repo:** `~/code/payments`
- **Test file:** `tests/test_webhooks.py`
- **Test:** `test_refund_webhook_retries`
- **Symptom:** The test fails in continuous integration (CI) about 1 run in 5. It has done this since 2026-12-05. The error is:
  `AssertionError: expected 3 calls, got 2`
- **Suspected cause (not verified):** The test waits with real `time.sleep`. On slow CI machines, the retry may not finish before the test checks the call count. Confirm or rule this out before you rely on it.

## Constraints

You must follow these rules:

- **Do not change the retry logic in `webhooks/retry.py`.** Another person is changing this file in PR #231. Your fix must stay in the test or in test helpers.
- **Do not hide the failure.** Do not skip the test, mark it `xfail`, or raise timeouts to mask the problem. Fix the timing or the test logic.
- **Do not change unrelated code.** Keep the diff small.

## Definition of done

Both of these must be true:

1. This command passes 50 of 50 runs on your machine:
   ```
   pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50
   ```
   The `--count` option needs the `pytest-repeat` plugin. If the command fails because the option is unknown, install the plugin and run it again.
2. A PR with the fix is open.

## What to return

Reply with these items:

- **Status:** Done, or not done.
- **Cause:** What made the test flaky. Say whether the suspected cause was correct.
- **PR link:** The URL of the PR you opened.
- **Command and output:** The exact command you ran and its final output.
- **Not done:** Anything you did not finish, and why.
