Here is where we are.

Four of the five tables are done: charges, customers, invoices and payouts. Each one is now in pay-v2. The row counts are the same as in pay-old for all four, 18.2 million rows in total. I made this check with scripts/verify_counts.sh.

The last table is refunds, and it is not done yet. The migration has to get a table lock first, and it is not able to get one. I think the nightly job recon-nightly is keeping the lock. That job goes on until 02:00 UTC. I am not sure about this yet.

My plan: I will do the refunds step again at 02:15 UTC. If all goes well, I think it will be done by 03:00 UTC.

Nothing here needs you right now. I will let you know if the plan changes.
