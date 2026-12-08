**TEAM, CLAUDE, PAYMENTS MIGRATION pay-old TO pay-v2, STATUS**

1. 4 of 5 tables COMPLETE: charges, customers, invoices, payouts. Row counts MATCH pay-old, 18.2M rows total, checked with scripts/verify_counts.sh.
2. refunds BLOCKED, waiting for table lock. Lock holder probably recon-nightly, which runs until 02:00 UTC. NOT CONFIRMED.
3. Retry refunds at 02:15 UTC. Expect COMPLETE by 03:00 UTC. NO ACTION REQUIRED from you.
