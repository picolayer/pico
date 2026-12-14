# Task: Fix flaky test `test_refund_webhook_retries`

You must fix a flaky test in the payments repo and open a pull request (PR) with the fix. A flaky test passes on some runs and fails on others, with no code change.

## Done means

1. This command passes 50 of 50 runs on your machine:

   ```
   pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50
   ```

   The `--count` option comes from the pytest-repeat plugin. Install it if it is missing.

2. A PR with the fix is open. Include the PR link in your report.

## Background

- Repo: `~/code/payments`. Check that it is a git repository before you start. If it is not, stop and report.
- Test file: `tests/test_webhooks.py`
- Since 2026-12-05, continuous integration (CI, the automated test runs) fails this test about 1 run in 5.
- Failure message: `AssertionError: expected 3 calls, got 2`
- Our guess, not yet checked: the test waits with real `time.sleep`. On slow CI machines, the retry may not finish before the test counts the calls. Confirm or rule this out. Do not assume it.

## Rules

- You must not change the retry logic in `webhooks/retry.py`. Another team's PR (#231) is changing that file. If the real cause is in that file, stop, do not edit it, and report what you found.
- You must not skip the test.
- You must not mark the test as expected to fail (pytest's `xfail`).
- You must not add longer timeouts to hide the failure.

## Steps

1. Read the test and the code it calls.
2. Reproduce the failure. Run the done command and record how many runs fail.
3. Confirm the cause. For example, check whether the test depends on real time.
4. Fix the test so it waits for the real condition, not a fixed time. For example, wait until the call count reaches 3, or control the clock in the test. Do not just sleep longer.
5. Run the done command. It must pass 50 of 50.
6. Run the whole file with `pytest tests/test_webhooks.py`. Confirm no other test breaks.
7. Commit the fix on a new branch and open a PR.

## Report back

Use this order:

- **Status:** done, or blocked
- **Cause:** what was wrong, and how you confirmed it
- **PR link**
- **Commands run:** each command, with its pass and fail counts
- **Not done:** anything left undone, and why
