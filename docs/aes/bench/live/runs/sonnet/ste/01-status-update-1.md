Four of the five tables are in pay-v2. The refunds table is not yet in pay-v2.

**Done:** charges, customers, invoices, and payouts. The row counts in pay-v2 match pay-old for all four tables. The total is 18.2M rows. I checked the counts with scripts/verify_counts.sh.

**Refunds:** The migration waits for a table lock. I think the nightly job recon-nightly holds the lock, but I did not confirm this. That job runs until 02:00 UTC.

**Plan:** I will start the refunds migration again at 02:15 UTC. I expect to finish by 03:00 UTC.

You do not need to do anything now.
