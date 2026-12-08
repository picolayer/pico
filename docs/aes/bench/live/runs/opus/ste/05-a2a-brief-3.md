**Task: Repair the test test_refund_webhook_retries, which fails at random on CI**

**Background**

- The repository is `~/code/payments`.
- The test is `test_refund_webhook_retries` in `tests/test_webhooks.py`.
- On CI, the test fails in approximately 1 of 5 runs. These failures started on 2026-12-05.
- The error is: `AssertionError: expected 3 calls, got 2`.
- I have a guess about the cause, but I did not verify it. I think that the test waits with a real `time.sleep`. Slow CI machines then miss a retry. Do not use this guess as a fact. Find the real cause.

**Limits**

- Do not change the retry logic in `webhooks/retry.py`. Another person changes this logic in PR #231. If the fix needs a change to this file, stop and tell me.
- Do not skip the test.
- Do not mark the test as xfail.
- Do not increase timeouts to hide the failure.

**Procedure**

1. Find the cause of the failure.
2. Make the fix outside `webhooks/retry.py`.
3. Run this command in `~/code/payments`:
   `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50`
   The `--count` option needs the pytest-repeat plugin.
4. Make sure that all 50 runs pass.
5. If a run fails, go back to step 1.
6. Open a PR with the fix.

**Completion**

The task is complete when these two conditions are true:

- The command in step 3 passes 50 of 50 runs on your local machine.
- A PR with the fix is open.

**Report**

Send me these items:

- The status: complete or not complete.
- The cause of the failure. Tell me if the cause is a fact that you verified or only a guess.
- The link to the PR.
- The command that you ran and its full output.
- All the items that you did not do, and the reason for each item.
