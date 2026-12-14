Status of the payments migration:

Four of five tables are done: charges, customers, invoices, and payouts. Their row counts match pay-old. The total is 18.2 million rows. I checked this with scripts/verify_counts.sh.

The fifth table, refunds, is blocked. The migration is waiting for a table lock. I think the nightly job recon-nightly holds the lock. That job runs until 02:00 UTC. I have not confirmed this yet.

My plan:
- Retry the refunds migration at 02:15 UTC.
- Expect the migration to finish by 03:00 UTC.

You do not need to do anything now.
