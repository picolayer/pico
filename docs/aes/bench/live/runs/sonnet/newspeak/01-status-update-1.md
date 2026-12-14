Payments migration: 4 of 5 tables done, pay-old to pay-v2.

Done: charges, customers, invoices, payouts. Rowcounts match pay-old on all 4, 18.2M rows total. Checked with scripts/verify_counts.sh.

Undone: refunds. Refunds waits for table lock. Lockholder thinked recon-nightly, but unchecked. Recon-nightly runs till 02:00 UTC.

Plan: retry refunds 02:15 UTC. Finish planned 03:00 UTC.

Nothing needs you.
