Where we are on the payments migration:

Done: 4 of 5 tables. These are charges, customers, invoices, and payouts. They are moved from pay-old to pay-v2. The row counts match on all four. The total is 18.2M rows. I checked this with scripts/verify_counts.sh.

Not done: refunds. The migration is waiting for a table lock. I think the nightly job recon-nightly holds the lock. This is not confirmed yet.

Next steps:
- The recon-nightly job runs until 02:00 UTC.
- I plan to retry the refunds migration at 02:15 UTC.
- I expect the full migration to finish by 03:00 UTC.

You do not need to do anything. I will report when refunds is done.
