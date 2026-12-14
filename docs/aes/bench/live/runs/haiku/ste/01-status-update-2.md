Four of the five tables are done. The migration moved charges, customers, invoices, and payouts from pay-old to pay-v2. The row counts match pay-old on all four tables. The total is 18.2M rows. We checked this with scripts/verify_counts.sh.

The refunds table is not done. The migration waits for a table lock. We think the nightly job recon-nightly holds this lock, but this is not confirmed. The job runs until 02:00 UTC.

We plan to retry the refunds table at 02:15 UTC. We expect the migration to finish by 03:00 UTC. If the retry fails, we check the lock holder again.

Nothing needs your action now.
