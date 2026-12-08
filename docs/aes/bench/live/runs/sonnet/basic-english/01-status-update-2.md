Four of the 5 tables are now moved from pay-old to pay-v2. These are charges, customers, invoices and payouts. The row counts are the same as on pay-old for all four, 18.2M rows in all. I did the check with scripts/verify_counts.sh.

The last table, refunds, has not moved yet. The move is waiting for a table lock. I think the nightly job recon-nightly has the lock, as it runs until 02:00 UTC, but I have not yet seen proof of this.

My plan is to try refunds again at 02:15 UTC. I expect the whole move to be complete by 03:00 UTC.

You do not have to do anything now.
