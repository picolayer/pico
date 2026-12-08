Four of the five tables are now moved from pay-old to pay-v2. These are charges, customers, invoices and payouts. The row counts match pay-old on all four, 18.2M rows in all. I did the check with scripts/verify_counts.sh.

The last table, refunds, is not moved yet. The migration is waiting for a table lock. I think the nightly job recon-nightly has the lock, as it runs until 02:00 UTC, but I have not seen proof of this.

My plan is to try refunds again at 02:15 UTC. I expect the whole job to be done by 03:00 UTC.

You do not have to do anything now.
