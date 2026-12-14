Paymigration: 4 of 5 tables done.

Done: charges, customers, invoices, payouts. Rowcounts in pay-v2 same as pay-old on all 4 (18.2M rows total). Checked with scripts/verify_counts.sh.

Refunds waitful: tablelock unfree. I thinked recon-nightly holds lock. It runs until 02:00 UTC. Unproved.

Plan: retry refunds 02:15 UTC. Finish by 03:00 UTC.

Userneed: none.
