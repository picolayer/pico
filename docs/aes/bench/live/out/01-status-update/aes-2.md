Four of the five tables are on `pay-v2`; `refunds` is the last one, and I expect to finish it by 03:00 UTC.

`charges`, `customers`, `invoices` and `payouts` are done. I ran `scripts/verify_counts.sh`, and the row counts match `pay-old` on all four, 18.2M rows in total.

The `refunds` migration is waiting for a table lock. I think the nightly job `recon-nightly` holds it, since that job runs until 02:00 UTC. I have not confirmed which process holds the lock. I will retry `refunds` at 02:15 UTC.

Nothing needs you.
