Doubleplus good progress. Four tables done, one stuck.

Done: charges, customers, invoices, payouts. Row counts match pay-old on all four. Total 18.2M rows. Checked with scripts/verify_counts.sh.

Not done: refunds. Migration waits on a table lock. I think the nightly job recon-nightly holds it. It runs until 02:00 UTC. Not confirmed.

Plan: retry refunds at 02:15 UTC. Expect finish by 03:00 UTC.

Nothing needed from you.
