Task: Fix a test that sometimes fails in the payments repo.

Repo: ~/code/payments

Problem: The test `test_refund_webhook_retries` in `tests/test_webhooks.py` fails about 1 time in 5 on the automatic test server. It has failed this way since 2026-12-05. The error is:

AssertionError: expected 3 calls, got 2

No code change causes this. The test sometimes passes and sometimes fails.

Our guess, not yet checked: the test waits with real time (`time.sleep`). On slow machines, the retry may not finish in time. Check this guess first.

Rules. Follow all of them:
- Do not change the retry logic in `webhooks/retry.py`. Another person is changing this file in pull request #231.
- Do not skip the test.
- Do not mark the test as expected to fail (`xfail`).
- Do not increase timeouts just to hide the problem.

Fix the real problem. You may change the test code. For example, you may wait for the retry in a reliable way instead of using a fixed sleep. Keep your changes inside `tests/test_webhooks.py` if you can. If you must change another file, explain why in your report.

The task is done only when both of these are true:
1. This command passes 50 of 50 runs on your machine:
   `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50`
   This command needs the `pytest-repeat` plugin. If it is missing, install it first.
2. A pull request with your fix is open.

Report back with:
- Status: done or not done.
- Cause: what was wrong.
- Pull request link.
- The exact command you ran, and its full output. Include the final summary line.
- Anything not done, and why.
