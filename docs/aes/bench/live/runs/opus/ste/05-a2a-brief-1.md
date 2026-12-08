**Task: Correct the flaky test `test_refund_webhook_retries`**

**Background**

- The repository is `~/code/payments`.
- The test is `test_refund_webhook_retries` in `tests/test_webhooks.py`.
- Since 2026-12-05, the test fails on CI in approximately 1 run of 5.
- The error is: `AssertionError: expected 3 calls, got 2`.
- I think that the test uses a real `time.sleep` to wait for the retries. On a slow CI machine, the test can then stop before the third retry occurs.
- I did not verify this. Find the real cause before you change the code.

**Limits**

- Do not change `webhooks/retry.py`. PR #231 changes the retry logic, and a different person owns that PR.
- If the fix needs a change in `webhooks/retry.py`, stop. Then tell me the cause and the change that you think is necessary.
- Do not skip the test.
- Do not mark the test `xfail`.
- Do not increase timeouts or sleep durations to hide the failure.

**Procedure**

1. Find the cause of the failure. Collect evidence for the cause.
2. Change the test so that its result does not depend on the speed of the machine.
3. If real time is the cause, replace the real time with a controlled clock. For example, mock `time.sleep`.
4. Make sure that pytest-repeat is installed.
5. Run this command: `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50`
6. Make sure that 50 of 50 runs pass. If a run fails, go back to step 1.
7. Open a PR with the fix.

**Completion conditions**

The task is complete when these two conditions are true:

- The command in step 5 passes 50 of 50 runs on your local machine.
- A PR with the fix is open.

**Report**

Send me a report with these items:

1. Status: complete, not complete, or stopped.
2. Cause: the cause of the failure and the evidence for it.
3. PR: the link to the PR.
4. Test: the command that you ran and its output. Give the summary line at a minimum.
5. Open items: the work that you did not do, and the reason.
