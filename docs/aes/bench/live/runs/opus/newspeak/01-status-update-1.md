Paymig: four of five tables doneful.

- **Done:** charges, customers, invoices, payouts. Rowcounts equal pay-old: 18.2M rows total. Verifyscript (scripts/verify_counts.sh) checked.
- **Undone:** refunds. Migration waits for tablelock. Lockholder unconfirmed; I think recon-nightly, which runs until 02:00 UTC.
- **Plan:** Retry refunds 02:15 UTC. Finish expected 03:00 UTC.

You need do nothing.
