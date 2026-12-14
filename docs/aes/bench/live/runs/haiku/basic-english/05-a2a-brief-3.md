Task: make a change so a test works every time.

Repo: ~/code/payments

Test: test_refund_webhook_retries in tests/test_webhooks.py

Facts:
- On CI, this test fails about 1 run in 5. It has done this since 2026-12-05.
- The error is: AssertionError: expected 3 calls, got 2
- My guess, not yet checked: the test waits with real time.sleep. On slow CI machines the retry may come too late, so the test sees 2 calls, not 3. Please check if this is true. If it is, make the test not depend on real time. For example, wait until the retry has happened, or use a fake clock.

Limits:
- Make no change to webhooks/retry.py. Another person is changing that file in PR #231.
- Do not take the test out. Do not mark it as expected to fail. Do not make the time limits longer to hide the problem.

Done when:
- This command gives good results in all 50 runs, on your machine: pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50 (this needs pytest-repeat)
- A PR with the fix is open.

Report back:
- Status
- Cause
- PR link
- The command you ran, and its output
- Anything not done
