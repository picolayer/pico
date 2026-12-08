**Report on test_refund_webhook_retries (PR #233)**

**Important:** I went against your rule. I made a 3-line change in `webhooks/retry.py`. PR #231 is making changes in the same file, so the two PRs will have a conflict. I have need of your decision before PR #233 may go in.

**Cause:** The test used the true `time.sleep`. On a slow machine, one retry came too late, and the test was not able to see it.

**What I did:**
- I made the test use a fake clock (freezegun).
- To get the fake clock into the code, I put a `clock` parameter in `webhooks/retry.py`. This is the 3-line change.
- I opened PR #233 with these changes.

**Test:** `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` gave `50 passed, 0 failed`. This was only on my machine. CI has not done its run yet.

**Ways forward (which one?):**
- **(a)** Let PR #231 go in first. Then I will put PR #233 on top of it with a rebase. This keeps the stronger fix, but PR #233 has to wait for PR #231.
- **(b)** I take the change in `retry.py` out of PR #233, and the test puts a patch on `time.sleep` in place of the fake clock. This keeps to your rule, but it is a weaker fix.
