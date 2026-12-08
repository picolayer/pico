**Payments migration: 4 of 5 tables done.**

- **Done:** charges, customers, invoices and payouts now live on pay-v2. Row counts match pay-old on all four (18.2M rows total), checked with `scripts/verify_counts.sh`.
- **Remaining:** refunds. The migration sits waiting for a table lock. I suspect the `recon-nightly` job holds it, since that job runs until 02:00 UTC, but I haven't confirmed this.
- **Next:** I'll retry refunds at 02:15 UTC and expect to finish by 03:00 UTC.

You don't need to do anything.
