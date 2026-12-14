Task: Fix a flaky test in the payments repository.

Background:

1. The repository is at ~/code/payments.
2. The flaky test is test_refund_webhook_retries in tests/test_webhooks.py.
3. The test fails on the build server about 1 run in 5.
4. The failures started on 2026-12-05.
5. The error message is: AssertionError: expected 3 calls, got 2

Our guess, not yet checked: the test waits with real time.sleep. On slow machines, the retry may not finish in time. Check this first. Do not assume it is true.

Rules you must follow:

- Do not change webhooks/retry.py. Another person is changing that file in pull request #231.
- Do not skip the test.
- Do not mark the test as expected to fail.
- Do not raise timeouts to hide the failure.

Steps:

1. Read tests/test_webhooks.py and webhooks/retry.py.
2. Confirm or reject the guess. Run the test many times to see the failure.
3. Fix the real cause in the test code or in other code outside webhooks/retry.py.
4. Run this command: pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50
   This command needs the pytest-repeat plugin. All 50 runs must pass.
5. Create a new branch, commit the fix, and open a pull request.

The task is done when both of these are true:

- The command in step 4 passes 50 of 50 runs on your machine.
- A pull request with the fix is open.

Report back with:

- Status: done or not done.
- Cause: what was wrong, and how you know.
- The pull request link.
- The exact command you ran, and its full output.
- Anything not done, and why.
