Here is where the payments migration stands.

**Status: 4 of 5 tables are done.**

| Table | Status |
|---|---|
| charges | Done |
| customers | Done |
| invoices | Done |
| payouts | Done |
| refunds | Blocked |

The four finished tables moved from pay-old to pay-v2. Row counts match on all four: 18.2 million rows in total. I checked them with `scripts/verify_counts.sh`.

**The blocker: refunds**

The migration for the refunds table is waiting for a table lock. I think the nightly job `recon-nightly` holds that lock. The job runs until 02:00 UTC. I have not confirmed this yet.

**Next steps**

1. I will retry the refunds migration at 02:15 UTC, after the job ends.
2. I expect the migration to finish by 03:00 UTC.
3. I will check the row counts again once refunds completes.

You do not need to do anything right now. I will tell you if the retry fails or if the lock comes from something other than `recon-nightly`.
