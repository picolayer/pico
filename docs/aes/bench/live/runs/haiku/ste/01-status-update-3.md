I moved four of the five tables from pay-old to pay-v2. The four tables are charges, customers, invoices, and payouts. Each table has the same row count as in pay-old. The total is 18.2M rows. I checked the counts with scripts/verify_counts.sh.

I did not move the refunds table yet. The migration stopped at a table lock on refunds. I think the nightly job recon-nightly holds the lock. This is not confirmed. The job runs until 02:00 UTC.

I will retry the refunds table at 02:15 UTC. I expect the migration to finish by 03:00 UTC. You do not need to act.
