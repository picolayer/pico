**Payments migration: 4 of 5 tables are complete.** You do not have to do anything.

**Complete:** charges, customers, invoices, and payouts. The row counts on pay-v2 are the same as the row counts on pay-old for all four tables (18.2M rows in total). I used `scripts/verify_counts.sh` to compare the counts.

**Not complete:** refunds. The migration cannot continue because a different process holds a lock on the refunds table. I think that the nightly job `recon-nightly` holds the lock. This job runs until 02:00 UTC. I did not confirm this.

**Next step:** I will try the refunds migration again at 02:15 UTC. I expect to complete it by 03:00 UTC.
