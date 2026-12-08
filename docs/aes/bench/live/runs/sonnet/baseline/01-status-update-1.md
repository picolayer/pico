4 of 5 tables are migrated, and the last one (refunds) is blocked on a table lock.

**Done:** charges, customers, invoices, and payouts are on pay-v2. Row counts match pay-old on all four (18.2M rows total), checked with `scripts/verify_counts.sh`.

**Blocked:** the refunds migration is waiting on a table lock. I suspect the nightly job `recon-nightly` is holding it, since it runs until 02:00 UTC, but I haven't confirmed that.

**Next:** I'll retry refunds at 02:15 UTC and expect to finish by 03:00 UTC.

Nothing needed from you right now.
