**USER, CLAUDE, PAYMENTS MIGRATION pay-old TO pay-v2, STATUS**

1. COMPLETE 4 of 5 tables: charges, customers, invoices, payouts. Row counts match pay-old, 18.2M rows total, verified with `scripts/verify_counts.sh`.
2. refunds HOLDING, waiting for table lock. Lock holder probably recon-nightly, which runs until 02:00 UTC. NOT CONFIRMED.
3. Retry refunds at 02:15 UTC. Expect completion by 03:00 UTC.

NO ACTION REQUIRED. Will report on completion.
