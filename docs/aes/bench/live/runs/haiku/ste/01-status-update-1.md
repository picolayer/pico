I migrated four of the five tables: charges, customers, invoices, and payouts. The row counts match pay-old. The total is 18.2 million rows. I checked the counts with scripts/verify_counts.sh.

The refunds table is not migrated yet. The migration cannot get a table lock. I think the nightly job recon-nightly holds the lock, but I have not confirmed this. The job runs until 02:00 UTC.

I plan to retry the refunds migration at 02:15 UTC. I expect to finish by 03:00 UTC. Nothing needs your action now.
