4 of 5 tables are migrated from `pay-old` to `pay-v2`, and the last one, `refunds`, is waiting on a table lock.

`charges`, `customers`, `invoices` and `payouts` are done. I ran `scripts/verify_counts.sh`, and row counts match `pay-old` on all four (18.2M rows in total).

The `refunds` migration cannot get its table lock. I think the nightly job `recon-nightly` holds it, since that job runs until 02:00 UTC. I have not confirmed this.

I will retry `refunds` at 02:15 UTC and expect to finish by 03:00 UTC. Nothing needs you before then.
