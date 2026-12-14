Four of five tables are migrated: charges, customers, invoices and payouts. Row counts match pay-old on all four, 18.2M rows in total, checked with scripts/verify_counts.sh.

The refunds table is blocked waiting for a table lock. I think the nightly job recon-nightly holds the lock, and it runs until 02:00 UTC. This is not confirmed.

I plan to retry the refunds migration at 02:15 UTC and expect it to finish by 03:00 UTC. Nothing is needed from you.
