**4 of 5 tables have moved; refunds should finish by 03:00 UTC.**

- **Done:** charges, customers, invoices, and payouts now live on pay-v2. Row counts match pay-old across all four (18.2M rows total), checked with `scripts/verify_counts.sh`.
- **Waiting:** the refunds migration needs a table lock it can't get yet. I suspect the nightly job `recon-nightly` holds it, since that job runs until 02:00 UTC, but I haven't confirmed that.
- **Next:** I'll retry refunds at 02:15 UTC.

Nothing needs your input.
