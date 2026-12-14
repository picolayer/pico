Task: Fix the flaky test test_refund_webhook_retries.

**Context**

The repo is at ~/code/payments. The test is in tests/test_webhooks.py. It fails on CI in about 1 run in 5. The failures started on 2026-12-05. The error is: AssertionError: expected 3 calls, got 2.

I think the test uses real time.sleep to wait. A slow CI machine can then miss a retry. This is a guess and I did not verify it. Find the real cause before you change any code. If the cause is different, fix the real cause and tell me.

**Rules**

- Do not change webhooks/retry.py. Another person changes this file in PR #231.
- Do not skip the test.
- Do not mark the test xfail.
- Do not increase timeouts to hide the failure.

**Steps**

1. Read the test and the code that it calls.
2. Find the cause of the failure.
3. Change the test so that it does not use real time. A fake clock or a mock is a good option.
4. Run this command: `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50`
5. Make sure that the command passes 50 of 50 runs on your machine. The command uses pytest-repeat.
6. Open a PR with the fix.

**Done**

The task is done when the command passes 50 of 50 runs and the PR is open.

**Report**

Send me these items:

- The status of the task.
- The cause of the failure.
- The link to the PR.
- The command that you ran and its full output.
- Anything that you did not do.
