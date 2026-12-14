**Task: Find and fix the cause of an intermittent test failure**

The repository is ~/code/payments. The test test_refund_webhook_retries is in tests/test_webhooks.py. On the CI system, this test fails one time in five runs. The failure started on 2026-12-05. The failure message is:
AssertionError: expected 3 calls, got 2

The lead agent thinks the cause is timing. The test waits with time.sleep, and a slow CI machine can miss a retry. We have not verified this. Verify it before you make a fix.

Do not change the retry logic in webhooks/retry.py. Pull request #231 changes this file. A change here causes conflicts and can hide the real cause.

Do not skip the test, mark it as xfail, or raise timeouts to hide the failure. These actions hide the failure. They do not fix it.

Read tests/test_webhooks.py and webhooks/retry.py.

Find each wait in the test that uses time.sleep.

Run this command 50 times before you change any code: pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50

Record how many runs pass and how many fail.

Change the test so that it waits for the expected calls, not for a fixed time, if the evidence supports this cause.

Run the command from the earlier step again. Confirm that it passes 50 of 50.

Commit the change to a new branch and open a pull request.

The task is done when the command passes 50 of 50 locally and a pull request with the fix is open.

If the cause is in webhooks/retry.py, stop and report it. Do not change that file.

Report these items: status, cause, pull request link, the exact commands you ran with their full output, and anything not done.
