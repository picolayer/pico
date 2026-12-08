**We are 4 of 5 tables done. The last table, refunds, should finish by 03:00 UTC. You don't need to do anything.**

## Done

These four tables are now on pay-v2:

- charges
- customers
- invoices
- payouts

Their row counts match pay-old: 18.2 million rows in total. I checked this with `scripts/verify_counts.sh`.

## Waiting: refunds

The refunds migration is waiting for a table lock. I think the nightly job `recon-nightly` holds that lock. The job runs until 02:00 UTC. I haven't confirmed that this job is the cause.

## Next steps

1. At 02:15 UTC, I retry the refunds migration.
2. I run the row-count check on refunds.
3. I expect to finish by 03:00 UTC.

If the retry fails, I'll look for what else holds the lock and update you.
