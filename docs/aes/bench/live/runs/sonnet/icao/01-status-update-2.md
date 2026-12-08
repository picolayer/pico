USER, CLAUDE. PAYMENTS MIGRATION STATUS.

Migration pay-old to pay-v2: 4 of 5 tables complete.

COMPLETE: charges, customers, invoices, payouts.
Row counts match pay-old on all four. Total 18.2M rows. Checked with scripts/verify_counts.sh.

REFUNDS: waiting for table lock.
Suspected holder: job recon-nightly, running until 02:00 UTC. NOT CONFIRMED.

PLAN: retry refunds at 02:15 UTC.
Expected completion 03:00 UTC.

No action required from you.
