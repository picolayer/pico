Task: fix a flaky test in the payments repository.

You work in ~/code/payments. The test test_refund_webhook_retries in tests/test_webhooks.py fails on the CI system about one run in five. The failures began on 2026-12-05. The failure message is: AssertionError: expected 3 calls, got 2.

The lead agent thinks the cause is a problem with time. The test uses real time.sleep calls to wait for retries. On a slow CI machine, the wait can end before the third call. We did not verify this cause. Your first task is to check it.

Warning: Do not change webhooks/retry.py. Pull request 231 changes this file, and a change here causes conflicts. If you find the cause in that file, stop and report it.

Warning: Do not skip the test, mark it as xfail, or raise timeouts to hide the failure. Each of these actions hides the defect, and the test no longer checks the retry behavior.

Steps:

1. Go to ~/code/payments.
2. Run the test before you change any code. Record how many runs pass:

   pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50

   This command needs the pytest-repeat plugin.
3. If all 50 runs pass before any change, stop and report this. Do not change the test.
4. Find each time.sleep call in the test.
5. Replace each time.sleep call with a wait for the expected call count, or with a fake clock.
6. Run the command from step 2 again. All 50 runs must pass.
7. Run the full file: pytest tests/test_webhooks.py.
8. Create a branch from the default branch.
9. Commit only the test changes.
10. Open a pull request. In the pull request text, write the cause, the fix, and the command output.

You finish the task when the command in step 2 passes 50 of 50 runs on your local machine, and a pull request with the fix is open.

Report these items:

- Status: done or not done.
- Cause: the verified cause of the failure, or state that it is not verified.
- Pull request link.
- The exact command you ran, and its output.
- Each item you did not finish, and the reason.
