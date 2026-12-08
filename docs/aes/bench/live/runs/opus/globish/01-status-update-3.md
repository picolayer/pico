The payments migration is 4 of 5 tables done. You do not need to do anything.

**Done (4 tables):**
- charges
- customers
- invoices
- payouts

I moved these from pay-old to pay-v2. I checked them with `scripts/verify_counts.sh`. The row counts match pay-old for all four tables. The total is 18.2M rows.

**Waiting (1 table): refunds**
- The refunds migration is waiting for a table lock.
- I think the nightly job `recon-nightly` holds this lock. This job runs until 02:00 UTC.
- I have not confirmed this yet.

**Next steps:**
- I will try refunds again at 02:15 UTC.
- I expect to finish the full migration by 03:00 UTC.

I will tell you when refunds is done and the counts match.
