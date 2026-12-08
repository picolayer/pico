4 of the 5 tables are moved from `pay-old` to `pay-v2`, and the last one, `refunds`, is waiting on a table lock.

The finished tables are `charges`, `customers`, `invoices` and `payouts`. Row counts match `pay-old` on all four, 18.2M rows in total. I checked this with `scripts/verify_counts.sh`.

The `refunds` migration cannot get its table lock. I think the nightly job `recon-nightly` holds it, since that job runs until 02:00 UTC. I have not confirmed this.

I will retry `refunds` at 02:15 UTC and expect to finish by 03:00 UTC. Nothing needs you right now.
