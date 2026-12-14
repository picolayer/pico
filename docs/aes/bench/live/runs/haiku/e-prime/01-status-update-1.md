Four of the five tables now live on pay-v2: charges, customers, invoices, and payouts. Row counts match pay-old for each one, 18.2M rows in total. I checked the counts with scripts/verify_counts.sh.

The refunds table stalled while it waited for a table lock. I suspect the nightly job recon-nightly holds the lock. That job runs until 02:00 UTC, but I have not confirmed this.

I plan to retry the refunds migration at 02:15 UTC and expect to finish all five tables by 03:00 UTC. You do not need to act now. I will report back after the retry.
