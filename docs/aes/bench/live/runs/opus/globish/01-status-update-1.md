The payments migration is almost done. Four of the five tables are moved. One table is waiting.

**Done (4 of 5 tables), from pay-old to pay-v2:**
- charges
- customers
- invoices
- payouts

The row counts on pay-v2 match pay-old for all four tables. This is 18.2M rows in total. I checked this with `scripts/verify_counts.sh`.

**Waiting: refunds**
The refunds migration waits for a table lock. I think the nightly job `recon-nightly` holds this lock. That job runs until 02:00 UTC. I have not confirmed this yet.

**Next step:**
I will try refunds again at 02:15 UTC. I expect to finish by 03:00 UTC.

You do not need to do anything. I will tell you when refunds is done.
