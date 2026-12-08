The migration is 4 of 5 tables done. I am moving them from the cluster pay-old to the cluster pay-v2.

**Done:** charges, customers, invoices, and payouts. The row counts match pay-old on all four tables. The total is 18.2M rows. I checked this with scripts/verify_counts.sh.

**Waiting:** refunds. The migration cannot get a lock on the table. I think the nightly job recon-nightly holds the lock. That job runs until 02:00 UTC. I have not confirmed this yet.

**Plan:** I will try refunds again at 02:15 UTC. I expect to finish by 03:00 UTC.

Nothing needs your action now.
