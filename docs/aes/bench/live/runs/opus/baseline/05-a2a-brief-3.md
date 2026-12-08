Please fix a flaky test in the payments repo at `~/code/payments`. The test is `test_refund_webhook_retries` in `tests/test_webhooks.py`. Since 2026-12-05 it has failed on CI about 1 run in 5 with `AssertionError: expected 3 calls, got 2`.

My guess is that the test waits using a real `time.sleep`, so a slow CI machine doesn't get to the third retry before the assertion runs. I haven't checked this. Read the test and the code it exercises before you trust the guess. The fact that it started on 2026-12-05 may point to a commit around that date, so git history is worth a look. If the real cause turns out to be different, fix that cause and tell me what it was.

Constraints:
- Don't modify `webhooks/retry.py`. Someone else's PR #231 is rewriting the retry logic, and any change there will conflict with theirs. If the only honest fix is in that file, stop and tell me rather than editing it.
- Don't skip the test, mark it xfail, or raise timeouts or sleep durations. Those hide the flakiness without fixing it. The fix should make the test deterministic, for example by controlling time or waiting on the actual retry calls instead of on wall-clock time.

The work is finished when `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` passes 50 of 50 locally (`--count` comes from pytest-repeat) and a PR containing the fix is open.

What to send back:
- Status: done, or how far you got.
- The cause you found, and whether it matched my guess or was something else.
- The PR link.
- The exact command you ran and its output, at least the summary line showing the pass count.
- Anything you didn't do or couldn't verify. Say so explicitly if you didn't reproduce the failure before fixing it.
