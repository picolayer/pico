Payments migration: 4 of 5 tables done.

Done: charges, customers, invoices, payouts. All 4 moved pay-old to pay-v2. Rowcounts match pay-old, 18.2M rows total. I checked with scripts/verify_counts.sh.

Refunds: not moved. Migration waits for table lock. I think recon-nightly holds lock. Recon-nightly runs until 02:00 UTC. Thinking unconfirmed.

Plan: retry refunds 02:15 UTC. Expect finish by 03:00 UTC.

Need from you: nothing.
