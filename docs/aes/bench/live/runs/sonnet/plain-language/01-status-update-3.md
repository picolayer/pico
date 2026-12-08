Four of the five tables are moved. The last one, refunds, is waiting on a table lock.

**Done:** charges, customers, invoices and payouts are now on pay-v2. Row counts match pay-old on all four, 18.2 million rows in total. I checked them with scripts/verify_counts.sh.

**Blocked:** the refunds migration can't get a lock on its table. I think the nightly job recon-nightly holds the lock. That job runs until 02:00 UTC. I haven't confirmed this yet.

**Next steps:**
- I retry refunds at 02:15 UTC, after recon-nightly should have finished.
- I expect to finish by 03:00 UTC.

Nothing needs you right now.
