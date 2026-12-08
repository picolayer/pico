I need you to find out why `test_refund_webhook_retries` is flaky and fix it. The test is in `tests/test_webhooks.py` in the repo at `~/code/payments`. Since 2026-12-05 it has failed on CI about one run in five with `AssertionError: expected 3 calls, got 2`. The job is done when the test passes reliably and a PR with the fix is open.

My guess about the cause has not been checked: the test may wait using real `time.sleep`, so a slow CI machine doesn't get to the third retry before the assertion runs. Treat that as a lead only. Read the test first and confirm or rule it out before you change anything. If the real cause turns out to be in the code under test and not in the test, stop and tell me before you fix it there.

Do not modify `webhooks/retry.py`. PR #231, which someone else owns, is changing the retry logic in that file, and edits from you would conflict with it. If the only real fix requires changing that file, don't make the change. Report back what would need to change and why. Also, the fix has to address the cause. Skipping the test, marking it xfail, or increasing timeouts only hides the flakiness, so none of those count.

To verify, run `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50`. The `--count` flag comes from pytest-repeat. It needs to pass 50 of 50 locally. If pytest-repeat isn't installed and you can't install it, tell me that. Don't substitute another check and report it as the same thing.

When you're done, send me:
- status: done, blocked, or partial
- the cause you found, and whether you confirmed it or are inferring it
- the PR link
- the exact verification command you ran and its output, including the pass count
- anything you didn't do or couldn't verify
