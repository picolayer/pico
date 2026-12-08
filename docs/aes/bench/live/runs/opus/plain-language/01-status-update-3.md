**Four of five tables are done. The last one, refunds, should finish by 03:00 UTC. You don't need to do anything.**

**Done (4 tables):** charges, customers, invoices, payouts.
- I checked them with `scripts/verify_counts.sh`. Their row counts match pay-old: 18.2 million rows in total.

**Waiting (1 table):** refunds.
- The migration is waiting for a lock on the table.
- I think the nightly job `recon-nightly` holds the lock. I haven't confirmed this. That job runs until 02:00 UTC.

**Next step:**
- I'll retry refunds at 02:15 UTC.
- I'll check its row count the same way and let you know when it's done.
