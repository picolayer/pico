Four of the five tables have moved to pay-v2, and the fifth, refunds, waits on a table lock.

**Done:** charges, customers, invoices, and payouts. Row counts match pay-old on all four, 18.2M rows in total. I checked them with scripts/verify_counts.sh.

**Blocked:** the refunds migration cannot get its table lock. I suspect the nightly job recon-nightly holds it, since that job runs until 02:00 UTC. I have not confirmed that yet.

**Next:** I will retry refunds at 02:15 UTC, after recon-nightly should have finished. If the lock clears, I expect to finish by 03:00 UTC.

Nothing needs your attention right now.
