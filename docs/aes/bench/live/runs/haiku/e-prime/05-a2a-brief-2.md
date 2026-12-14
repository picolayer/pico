Fix the flaky test `test_refund_webhook_retries`.

Repo: `~/code/payments`
Test: `tests/test_webhooks.py`, function `test_refund_webhook_retries`

Since 2026-12-05, CI failed this test in about 1 of every 5 runs with:

```
AssertionError: expected 3 calls, got 2
```

My working hypothesis, which I have not verified: the test waits with real `time.sleep`. On slow CI machines, the retry may not finish before the assertion runs. Confirm or reject this with evidence. Do not assume it.

Constraints:
- Do not change the retry logic in `webhooks/retry.py`. Another person's PR #231 changes that file. Leave that file alone.
- Do not skip the test, mark it xfail, or raise timeouts to hide the failure.

Steps:
1. `cd ~/code/payments`.
2. Reproduce the failure. Record how many runs fail and the output of each failure.
3. Confirm or reject the `time.sleep` hypothesis.
4. Fix the test so it waits on the observable condition, for example by polling for the expected call count with a bounded wait, or by injecting a controllable clock. Do not change `webhooks/retry.py`.
5. Run `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` (pytest-repeat). It must pass 50 of 50.
6. Open a PR with the fix.

Done when the 50-of-50 local run passes and the PR is open.

Report back:
- Status: done or not done
- Cause, with the evidence that supports it
- PR link
- The exact command you ran and its output, at least the summary line
- Anything not done, and why
