**Payments migration: 4 of 5 tables are complete.** You do not have to do an action.

**Complete:** charges, customers, invoices, and payouts. On all four tables, the row counts on pay-v2 are the same as on pay-old (18.2M rows in total). I did this check with scripts/verify_counts.sh.

**Not complete:** refunds. The migration cannot get a table lock on this table. I think that the nightly job recon-nightly holds the lock, but I did not confirm this. That job runs until 02:00 UTC.

**Next step:** At 02:15 UTC, I will try the refunds migration again. I think that the migration will be complete by 03:00 UTC.
