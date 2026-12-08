The migration of the payments tables from pay-old to pay-v2 is 4 of 5 tables complete.

**Complete:** charges, customers, invoices, and payouts. The row counts on pay-v2 are the same as on pay-old for all 4 tables (18.2M rows in total). I used `scripts/verify_counts.sh` to compare the counts.

**Not complete:** refunds. The migration cannot start until it gets a lock on the table. I think that the nightly job `recon-nightly` has the lock. This job stops at 02:00 UTC. I did not confirm this cause.

**Next step:** I will try the refunds table again at 02:15 UTC. I expect to complete the migration by 03:00 UTC.

You do not have to do anything.
