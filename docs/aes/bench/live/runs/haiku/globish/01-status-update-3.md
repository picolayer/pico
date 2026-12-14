Where we are on the payments migration:

Four of five tables are done:
- charges
- customers
- invoices
- payouts

Row counts match pay-old on all four. Total: 18.2M rows. I checked this with scripts/verify_counts.sh.

One table is blocked:
- refunds: the migration is waiting for a table lock.

I think the nightly job recon-nightly holds the lock. That job runs until 02:00 UTC. I have not confirmed this yet.

Next steps:
- I will retry the refunds migration at 02:15 UTC.
- I expect to finish by 03:00 UTC.

You do not need to do anything now.
