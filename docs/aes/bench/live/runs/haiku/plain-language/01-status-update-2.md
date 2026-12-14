**Status: 4 of 5 tables are done. The refunds table is blocked.**

**Done (verified):**
- charges
- customers
- invoices
- payouts

Row counts match `pay-old` on all four. That is 18.2M rows in total. I checked them with `scripts/verify_counts.sh`.

**Blocked:**
- **refunds:** The migration is waiting for a table lock. I think the nightly job `recon-nightly` holds the lock. That job runs until 02:00 UTC. I have not confirmed this yet.

**Next steps:**
1. I retry the refunds migration at 02:15 UTC.
2. I expect the migration to finish by 03:00 UTC.

You do not need to do anything.
