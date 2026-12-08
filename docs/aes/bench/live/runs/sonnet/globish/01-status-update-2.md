The migration is 4 tables done out of 5. One table, refunds, is still waiting.

**Done:** charges, customers, invoices and payouts are now in pay-v2. The row counts match pay-old on all four tables. The total is 18.2M rows. I checked this with scripts/verify_counts.sh.

**Waiting:** the refunds migration cannot get a lock on its table. I think the nightly job recon-nightly holds the lock. That job runs until 02:00 UTC. I have not confirmed this yet.

**Plan:** I will try refunds again at 02:15 UTC. I expect the work to finish by 03:00 UTC.

You do not need to do anything now.
