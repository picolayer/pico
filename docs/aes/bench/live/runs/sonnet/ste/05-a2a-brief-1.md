Fix the flaky test `test_refund_webhook_retries` in `tests/test_webhooks.py`. The repository is `~/code/payments`.

**Problem**
The test fails on CI in about 1 run in 5. The failures started on 2026-12-05. The error is `AssertionError: expected 3 calls, got 2`.

**Possible cause (not verified)**
I think the test waits with real `time.sleep`. A slow CI machine can then miss one retry. This is only a guess. Find the real cause before you change code. If the cause is different, fix the real cause.

**Rules**
Do not change `webhooks/retry.py`. PR #231 from another person changes this file, and your change can cause a conflict.

Do not skip the test. Do not mark the test `xfail`. Do not raise timeouts to hide the failure.

Change only the test code. For example, replace the real `time.sleep` with a fake clock or a mock.

**Steps**
1. Read the test and `webhooks/retry.py`.
2. Find the cause of the failure.
3. Fix the cause in the test code.
4. Run `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50`. This command uses pytest-repeat.
5. Make sure that 50 of 50 runs pass locally.
6. Open a PR with the fix.

**Done when**
The command in step 4 passes 50 of 50 runs locally, and the PR is open.

**Report**
Send me these items:
- The status of the task.
- The cause of the failure.
- The link to the PR.
- The command you ran and its full output.
- Anything you did not do.

If you cannot finish a step, stop and tell me what blocks you.
