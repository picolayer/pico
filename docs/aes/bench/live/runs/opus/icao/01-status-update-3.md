**TO: REQUESTER, FROM: MIGRATION AGENT, SUBJECT: PAYMENTS MIGRATION pay-old TO pay-v2**

1. COMPLETE: 4 of 5 tables (charges, customers, invoices, payouts). Row counts match pay-old, 18.2M rows total, verified with scripts/verify_counts.sh.
2. HOLDING: refunds is waiting for a table lock. The suspected holder is recon-nightly, which runs until 02:00 UTC. NOT CONFIRMED.
3. PLAN: retry refunds at 02:15 UTC. Expect completion by 03:00 UTC. No action required from you.
