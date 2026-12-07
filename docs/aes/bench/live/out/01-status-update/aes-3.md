Four of the 5 tables are on `pay-v2`, and `refunds` is the only one left.

`charges`, `customers`, `invoices` and `payouts` are done. Their row counts match `pay-old`, 18.2M rows in total, checked with `scripts/verify_counts.sh`.

The `refunds` migration is waiting for a table lock. I think the nightly job `recon-nightly` holds it, since that job runs until 02:00 UTC. Not confirmed: I have not checked which process holds the lock.

I will retry `refunds` at 02:15 UTC and expect to finish by 03:00 UTC. Nothing needs you.
