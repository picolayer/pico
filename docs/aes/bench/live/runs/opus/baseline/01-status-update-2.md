4 of 5 tables are migrated to pay-v2; only `refunds` is left.

- **Done:** `charges`, `customers`, `invoices`, `payouts`. Row counts match pay-old on all four (18.2M rows total), checked with `scripts/verify_counts.sh`.
- **Blocked:** `refunds` is waiting on a table lock. I think the `recon-nightly` job is holding it, since that job runs until 02:00 UTC, but I haven't confirmed this.
- **Next:** I'll retry `refunds` at 02:15 UTC and expect the migration to finish by 03:00 UTC.

Nothing needed from you.
