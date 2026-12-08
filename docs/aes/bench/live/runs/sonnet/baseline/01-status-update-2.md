Four of the five tables are migrated and verified. The fifth, refunds, is blocked on a table lock.

**Done:** charges, customers, invoices, and payouts are now on pay-v2. Row counts match pay-old on all four, 18.2M rows in total. I checked them with `scripts/verify_counts.sh`.

**Blocked:** the refunds migration is waiting on a table lock. I think the nightly job `recon-nightly` holds it, since it runs until 02:00 UTC, but I haven't confirmed that.

**Next:** I'll retry refunds at 02:15 UTC, after that job should have finished. If the lock is released by then, I expect to be done by 03:00 UTC.

Nothing is needed from you right now.
