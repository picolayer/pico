4 of the 5 tables are migrated, and refunds is the one left, blocked on a table lock.

- **Done:** charges, customers, invoices, and payouts are now on pay-v2. Row counts match pay-old on all four (18.2M rows in total), checked with `scripts/verify_counts.sh`.
- **Blocked:** the refunds migration is waiting for a table lock. I think the nightly job `recon-nightly` holds it, since that job runs until 02:00 UTC, but I haven't confirmed that.
- **Next:** I'll retry refunds at 02:15 UTC and expect to finish by 03:00 UTC.

Nothing is needed from you right now.
