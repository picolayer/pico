4 of 5 tables are on pay-v2; refunds is the only one left, and I expect it done by about 03:00 UTC.

- **Done:** charges, customers, invoices, payouts. Row counts match pay-old on all four (18.2M rows total), checked with `scripts/verify_counts.sh`.
- **Waiting:** refunds can't get a table lock. I think the nightly `recon-nightly` job is holding it, since that job runs until 02:00 UTC, but I haven't confirmed it.
- **Next:** I'll retry refunds at 02:15 UTC, after recon-nightly should have finished.

Nothing is needed from you.
