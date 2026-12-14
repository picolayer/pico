Here's where the payments migration stands.

**Done (4 of 5 tables):** charges, customers, invoices, and payouts have been moved from pay-old to pay-v2. Row counts match pay-old on all four, 18.2M rows in total. I checked this with `scripts/verify_counts.sh`.

**Blocked (1 table):** refunds is waiting on a table lock. I think the nightly job `recon-nightly` is holding it, and that job runs until 02:00 UTC. I haven't confirmed this yet, so it's my working theory.

**Next steps:**
- Retry the refunds migration at 02:15 UTC, after the nightly job should be finished.
- If the lock is still held then, I'll look into what's holding it before retrying again.
- I expect the whole migration to finish by 03:00 UTC.

Nothing needs your input right now. I'll let you know if the plan changes or if the refunds retry fails.
