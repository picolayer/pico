# Task: Find and correct the cause of an intermittent test failure

## Background

The repository is `~/code/payments`. The test `test_refund_webhook_retries` in `tests/test_webhooks.py` fails at random on CI. It fails in approximately 1 of 5 runs. The failures started on 2026-12-05. The error message is:

```
AssertionError: expected 3 calls, got 2
```

I think that the test waits with a real `time.sleep`. Thus, a slow CI machine can miss a retry. I did not verify this. Examine the test and find the real cause before you make a change.

## Limits

- Do not change `webhooks/retry.py`. Another person changes the retry logic in PR #231. A change to this file will cause a conflict with that PR.
- If you think that the cause is in `webhooks/retry.py`, stop. Tell me the cause and do not change the file.
- Do not skip the test. Do not mark the test as `xfail`. Do not increase timeouts to hide the failure. These changes do not correct the cause.

## Procedure

1. Read `tests/test_webhooks.py` and find `test_refund_webhook_retries`.
2. Find the cause of the failure.
3. Correct the cause in the test or in the test fixtures.
4. Install `pytest-repeat` if it is not installed.
5. Run this command:
   ```
   pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50
   ```
6. Make sure that all 50 runs pass. If one run fails, return to step 2.
7. Open a PR with the correction. In the PR description, write the cause and the change.

## Completion

The task is complete when these two conditions are true:

- All 50 runs of the command in step 5 pass on your local machine.
- A PR with the correction is open.

## Report

Send me these items:

1. Status: complete, or not complete.
2. Cause: what caused the failure. Write if you verified the cause, or if it is a guess.
3. PR link.
4. The command that you ran and its output. Include the summary line with the number of passed runs.
5. Work that you did not do, and why.
