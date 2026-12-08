Four of five tables are done; only `refunds` is left, and you don't need to do anything.

- **Done:** `charges`, `customers`, `invoices`, `payouts` are on pay-v2. Row counts match pay-old on all four (18.2M rows in total), checked with `scripts/verify_counts.sh`.
- **Blocked:** `refunds` is waiting for a table lock. I think the nightly `recon-nightly` job holds it, since that job runs until 02:00 UTC, but I haven't confirmed that.
- **Next:** I'll retry `refunds` at 02:15 UTC and expect to finish by 03:00 UTC.
