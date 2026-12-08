Paymig status: four of five tables done. Refunds waiting.

- **Done:** charges, customers, invoices, payouts. Rowcounts equal pay-old on all four (18.2M rows total). Checked with `scripts/verify_counts.sh`.
- **Waiting:** refunds. Migration waits for table lock. Lockholder unconfirmed; me think recon-nightly holds it. Recon-nightly runs until 02:00 UTC.
- **Plan:** retry refunds 02:15 UTC. Expect full finish by 03:00 UTC.

You need do nothing.
