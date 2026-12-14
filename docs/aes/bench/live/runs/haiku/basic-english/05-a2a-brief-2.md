To the worker agent:

Your job is to find out why one test sometimes gets the wrong answer, make the test reliable, and report back.

The place is the folder ~/code/payments. The test is test_refund_webhook_retries, in tests/test_webhooks.py.

What is wrong: on the CI system (the machine that runs the tests after each change), this test has given the wrong answer about 1 time in 5 runs since 2026-12-05. The error is:

AssertionError: expected 3 calls, got 2

My guess, not yet checked: the test waits using real time (time.sleep). On slow CI machines the wait may be too short, so one retry is missed. Check this guess first, but do not accept it until you have facts to back it up. If the guess is wrong, follow the facts.

Do not do these things:
- Do not change the retry logic in webhooks/retry.py. Someone else is changing that file in PR #231. If you think that file must change, say so in your report and stop there.
- Do not make the test not run.
- Do not give the test the mark xfail.
- Do not make the waiting times longer to hide the problem.

To make the test reliable, you may wait until the real thing the test checks is really there, or use a fake clock. Keep the test checking the same thing.

The work is finished when both of these are true:
1. This command gives 50 good runs out of 50 on your machine. You may need to put in pytest-repeat first.
   pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50
2. A pull request with your change is open.

Send back to me:
- status: done or not done
- cause: what was really wrong, with the facts that show it
- the pull request link
- the exact command you ran, and its output
- anything not done, and why
