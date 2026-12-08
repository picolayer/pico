The payments migration is 4 of 5 tables done, and nothing needs you.

`charges`, `customers`, `invoices` and `payouts` are on `pay-v2`. Their row counts match `pay-old`: 18.2M rows, checked with [`scripts/verify_counts.sh`](https://github.com/acme/payments/blob/main/scripts/verify_counts.sh).

`refunds` is waiting for a table lock. The nightly job `recon-nightly` most likely holds it until 02:00 UTC; I have not confirmed that. I will retry at 02:15 UTC and expect to finish by 03:00 UTC.
