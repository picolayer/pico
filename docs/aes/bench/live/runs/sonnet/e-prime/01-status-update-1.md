Four of the five tables have moved from pay-old to pay-v2: charges, customers, invoices, and payouts. Row counts match pay-old on all four, 18.2M rows in total. I checked them with scripts/verify_counts.sh.

The refunds table remains. Its migration waits on a table lock. I suspect the nightly job recon-nightly holds that lock, since it runs until 02:00 UTC, but I haven't confirmed that.

I plan to retry refunds at 02:15 UTC and expect to finish by 03:00 UTC. Nothing needs your action right now.
