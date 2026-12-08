**Paymig (pay-old → pay-v2): four tables of five done.**

**Done** (rowcounts equal pay-old, 18.2M rows total, checked with `scripts/verify_counts.sh`):
- charges
- customers
- invoices
- payouts

**Undone:** refunds. Migration waits for table lock. Lockholder thinkwise recon-nightly, but uncheckeds. recon-nightly runs until 02:00 UTC.

**Plan:** retry refunds 02:15 UTC. Expect finish 03:00 UTC.

**You:** no action needful.
