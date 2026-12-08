The payments migration is almost done. 4 of the 5 tables are moved. You do not need to do anything.

**Done (4 tables):** charges, customers, invoices, payouts.
- These tables are now on pay-v2.
- The row counts on pay-v2 match pay-old for all four. The total is 18.2M rows.
- I checked the counts with `scripts/verify_counts.sh`.

**Waiting (1 table):** refunds.
- The migration needs a lock on this table. It is still waiting for that lock.
- I think the nightly job `recon-nightly` holds the lock. This job runs until 02:00 UTC.
- I have not confirmed this yet. It is my best guess.

**Next steps:**
- I will try the refunds table again at 02:15 UTC.
- I expect to finish the full migration by 03:00 UTC.

Again: you do not need to do anything. I will tell you when refunds is done.
