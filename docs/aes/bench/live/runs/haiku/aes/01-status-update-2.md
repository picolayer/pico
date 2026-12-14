Four of five tables are migrated: charges, customers, invoices and payouts. Row counts match pay-old on each, 18.2M rows in total, verified with scripts/verify_counts.sh.

The refunds table is blocked on a table lock. I think the nightly job recon-nightly holds that lock until 02:00 UTC, but I have not confirmed it.

I plan to retry refunds at 02:15 UTC and expect the migration to finish by 03:00 UTC. That estimate depends on the lock clearing at 02:00 UTC as I expect.
