Plusgood progress. Four tables done: charges, customers, invoices, payouts. Moved from pay-old to pay-v2. Row counts match on all four, 18.2M rows total. Checked with scripts/verify_counts.sh.

One table left: refunds. Stuck. Migration waits for a table lock. Suspect recon-nightly holds it. That job runs until 02:00 UTC. Not confirmed.

Plan: retry refunds at 02:15 UTC. Expect finish by 03:00 UTC.

Nothing needed from you.
