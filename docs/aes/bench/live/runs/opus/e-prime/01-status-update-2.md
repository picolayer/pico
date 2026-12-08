**Four of five tables now live on pay-v2:** charges, customers, invoices, and payouts. Row counts match pay-old on all four (18.2M rows in total). I checked them with `scripts/verify_counts.sh`.

**Refunds remains.** The migration has stalled waiting for a table lock. I suspect the `recon-nightly` job holds that lock, since it runs until 02:00 UTC, but I haven't confirmed it.

**Next:** I'll retry refunds at 02:15 UTC and expect to finish by 03:00 UTC. You don't need to do anything.
