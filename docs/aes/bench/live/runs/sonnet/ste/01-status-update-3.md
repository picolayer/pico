Four of the 5 tables are done. I moved charges, customers, invoices, and payouts from pay-old to pay-v2. The row counts match pay-old on all four tables, with 18.2M rows in total. I checked the counts with scripts/verify_counts.sh.

The refunds table is not done. The migration waits for a table lock. I think the nightly job recon-nightly holds the lock. That job runs until 02:00 UTC. I did not confirm this.

I will retry refunds at 02:15 UTC. I expect to finish by 03:00 UTC. Nothing needs you now.
