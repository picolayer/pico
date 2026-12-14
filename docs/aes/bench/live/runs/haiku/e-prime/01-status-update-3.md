Four of five tables have moved to pay-v2: charges, customers, invoices, and payouts. I checked row counts against pay-old for all four, and they match at 18.2M rows total. I used scripts/verify_counts.sh for the check.

The refunds table stalled while it waits for a table lock. I think the nightly job recon-nightly holds that lock. It runs until 02:00 UTC. I have not confirmed this yet.

I plan to retry the refunds migration at 02:15 UTC. I expect it to finish by 03:00 UTC.

You do not need to act. I will report back if the retry fails or if another process holds the lock.
