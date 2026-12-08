**Task:** put right the test `test_refund_webhook_retries` in `~/code/payments` (file `tests/test_webhooks.py`), so that it gives the same answer every time.

**Facts:**
- On CI this test goes wrong about 1 time in 5, starting from 2026-12-05. The error is:
  `AssertionError: expected 3 calls, got 2`
- My guess, not checked: the test has a real `time.sleep` in it, so on slow CI machines one retry does not come in time. Before you make a change, see if this is true. If the cause is some other thing, say so.

**Limits:**
- Make no changes in `webhooks/retry.py`. PR #231, by another person, is making changes to the retry logic there.
- Do not put the test out of the way: no skip, no xfail, no greater timeouts. Your change has to take away the cause, not keep it from being seen.

**Done when:**
1. On your machine, this command gives 50 tests of 50 with no error (pytest-repeat has to be in place):
   `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50`
2. A PR with the change is open.

**Send back:**
- Status: done or not done
- The cause, and how you saw that it was the cause
- The PR link
- The command you put in, and its output (at least the last lines)
- Any part of the above you were not able to do, and the reason
