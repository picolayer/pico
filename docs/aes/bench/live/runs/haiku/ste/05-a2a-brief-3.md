**Task: Fix the flaky test test_refund_webhook_retries**

**Background**

The test test_refund_webhook_retries in the file tests/test_webhooks.py fails on the CI system about one run in five. The failure started on 2026-12-05. The error is: AssertionError: expected 3 calls, got 2. The cause is a guess and is not verified. The test waits with a real time.sleep call. A slow CI machine can miss a retry.

**Limits**

Do not change the retry logic in webhooks/retry.py. Another pull request, PR #231, changes this file, and your change causes merge conflicts with it.

Do not skip the test, mark it xfail, or raise a timeout to hide the failure. These actions hide the fault and do not fix it.

**Steps**

1. Go to the repository ~/code/payments.
2. Read the test test_refund_webhook_retries in tests/test_webhooks.py.
3. Check whether the test depends on the fixed sleep time.
4. Change the test so that it waits for the expected number of calls and not for a fixed time.
5. Run pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50.
6. If pytest reports an unknown option, install pytest-repeat and run the command again.
7. Check that the output shows 50 passed and no failed.
8. Open a pull request with the fix.

**Done when**

The task is done when both of these are true: the command in step 5 passes 50 of 50 locally, and a pull request with the fix is open.

**Report**

Report these items to the lead agent: status, cause, the pull request link, the exact command you ran with its full output, and each item that is not done.
