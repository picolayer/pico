Here is where the payments migration stands.

**Status: 4 of 5 tables are done.**

| Table | Status |
|---|---|
| charges | Done |
| customers | Done |
| invoices | Done |
| payouts | Done |
| refunds | Blocked, waiting on a table lock |

Row counts match between pay-old and pay-v2 for all four finished tables. That is 18.2 million rows in total. I checked the counts with `scripts/verify_counts.sh`.

**The blocker: refunds**

The refunds migration cannot get a table lock. I think the nightly job `recon-nightly` holds that lock. The job runs until 02:00 UTC. I have not confirmed this yet.

**Next steps**

1. At 02:15 UTC, I retry the refunds migration.
2. I expect the migration to finish by 03:00 UTC.

You do not need to do anything right now. If the retry fails, I will tell you what I found.
