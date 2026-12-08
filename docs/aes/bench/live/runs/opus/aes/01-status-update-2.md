Four of the 5 tables are moved from `pay-old` to `pay-v2`, and I expect the last one, `refunds`, to finish by 03:00 UTC.

The four done tables are `charges`, `customers`, `invoices` and `payouts`. I ran `scripts/verify_counts.sh`, and the row counts match `pay-old` on all four, 18.2M rows in total.

The `refunds` migration is waiting for a table lock. I think the nightly job `recon-nightly` holds the lock, because that job runs until 02:00 UTC. I have not confirmed this. I will retry `refunds` at 02:15 UTC.

You do not need to do anything.
