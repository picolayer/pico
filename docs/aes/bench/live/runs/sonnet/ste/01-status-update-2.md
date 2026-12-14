Four of the five tables are done. The refunds table is not done yet.

The charges, customers, invoices, and payouts tables are on pay-v2. The row counts match pay-old on all four tables, with 18.2M rows in total. I used scripts/verify_counts.sh to check the counts.

The refunds migration waits for a table lock. I think the nightly job recon-nightly holds the lock, but I did not confirm this. That job runs until 02:00 UTC.

I will try the refunds migration again at 02:15 UTC. I expect to finish by 03:00 UTC.

You do not need to do anything now.
