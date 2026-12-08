USER, CLAUDE, PAYMENTS MIGRATION STATUS.

Migration pay-old to pay-v2, 5 tables.

Four tables complete: charges, customers, invoices, payouts. Row counts match pay-old, 18.2M rows total. Verified with scripts/verify_counts.sh.

Refunds table: migration waiting for table lock. Lock holder probably recon-nightly, running until 02:00 UTC. NOT CONFIRMED.

Plan: retry refunds at 02:15 UTC. Expected completion 03:00 UTC.

No action required from you.
