Four of the 5 tables are on `pay-v2`, and the last one, `refunds`, should finish by 03:00 UTC.

The four done tables are `charges`, `customers`, `invoices` and `payouts`. Their row counts match `pay-old`, 18.2M rows in total. I checked this with `scripts/verify_counts.sh`.

The `refunds` migration is waiting for a table lock. I think the nightly job `recon-nightly` holds the lock, because that job runs until 02:00 UTC. I have not confirmed this.

I will retry `refunds` at 02:15 UTC. You do not need to do anything.
