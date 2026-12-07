Four of the 5 tables are on `pay-v2`, and only `refunds` remains. I expect to finish by 03:00 UTC.

`charges`, `customers`, `invoices` and `payouts` are done. I ran `scripts/verify_counts.sh`, and row counts match `pay-old` on all four, 18.2M rows in total.

The `refunds` migration is waiting for a table lock. I think the nightly job `recon-nightly` holds it, since that job runs until 02:00 UTC. I have not confirmed this. I will retry `refunds` at 02:15 UTC.

Nothing needs you right now.
