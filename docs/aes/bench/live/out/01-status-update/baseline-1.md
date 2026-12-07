**4 of 5 tables done. refunds is blocked on a table lock.**

- **Done:** charges, customers, invoices, payouts. Row counts match pay-old on all four (18.2M rows total), checked with `scripts/verify_counts.sh`.
- **Blocked:** refunds is waiting for a table lock. I think `recon-nightly` holds it, since that job runs until 02:00 UTC. I haven't confirmed this.
- **Next:** I'll retry refunds at 02:15 UTC and expect to finish by 03:00 UTC.

You don't need to do anything.
