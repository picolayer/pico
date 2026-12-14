Task: Fix the flaky test test_refund_webhook_retries in the payments repository.

**Context**

The repository is at ~/code/payments. The test is in tests/test_webhooks.py. It fails on CI about 1 run in 5. The failures started on 2026-12-05. The error is: AssertionError: expected 3 calls, got 2.

I have a guess about the cause, but I did not verify it. I think the test waits with real time.sleep. A slow CI machine can then miss a retry. Verify this guess before you act on it. If the guess is wrong, find the true cause.

**Warnings**

Do not change webhooks/retry.py. Another person changes this file in PR #231, and your change can cause a conflict.

Do not skip the test. Do not mark it xfail. Do not raise timeouts. These actions hide the fault and do not fix it.

**Steps**

1. Read the test and the code that it calls.
2. Find the cause of the failure.
3. Fix the cause in the test or in the test fixtures. If the cause is real time.sleep, replace it with a mock or a fake clock.
4. Run this command: `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50`
5. Make sure that 50 of 50 runs pass. This command uses pytest-repeat.
6. Open a PR with the fix.

**Done**

The task is done when the command passes 50 of 50 locally and the PR is open. If you cannot reach this state, do not say that the task is done. Tell me what stopped you.

**Report**

Send me this information:
- The status of the task.
- The cause of the failure, and if my guess was right or wrong.
- The link to the PR.
- The exact command that you ran, and its output.
- Anything that you did not do.
