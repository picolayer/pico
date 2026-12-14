Fixtest_refund_webhook_retries: flaky. Cause: test used real time.sleep; slow machine missed one retry.

Done: test now uses fake clock (freezegun). Local: `pytest tests/test_webhooks.py -k test_refund_webhook_retries --count 50` gave 50 passed, 0 failed. CI not run yet. PR #233 opened.

Problem: to inject fake clock I added clock parameter to webhooks/retry.py (3 lines). Violates constraint. PR #231 also changes that file: conflict.

Options:
(a) Merge #231 first, rebase #233 on it. Keeps clock fix.
(b) Drop retry.py change, patch time.sleep in test. Weaker fix.

Need decision: a or b.
