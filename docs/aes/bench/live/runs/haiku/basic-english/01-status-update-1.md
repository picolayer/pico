Four of the five tables are moved: charges, customers, invoices and payouts. The row counts on pay-v2 match pay-old. The total is 18.2 million rows. I checked this with scripts/verify_counts.sh.

The fifth table is refunds. That move is stuck and is waiting for a table lock. I think the night job recon-nightly holds the lock. That job runs until 02:00 UTC. I am not sure yet, so this is only my guess.

I will try the refunds move again at 02:15 UTC. I think the whole migration will be done by 03:00 UTC. If the move fails again, I will tell you what I found.

You do not need to do anything now. I will send you a note when refunds is done.
