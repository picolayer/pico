The migration is 4 of 5 tables done. I am moving them from the database cluster pay-old to pay-v2.

**Done:** charges, customers, invoices and payouts. The row counts match pay-old on all four tables. The total is 18.2M rows. I checked this with scripts/verify_counts.sh.

**Waiting:** the refunds table. The migration cannot get a table lock on it. I think the nightly job recon-nightly holds the lock. That job runs until 02:00 UTC. I have not confirmed this yet.

**Plan:** I will retry refunds at 02:15 UTC. I expect to finish by 03:00 UTC.

You do not need to do anything now.
