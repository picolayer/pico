Plusgood progress. Four tables done. Row counts match pay-old.

Done:
- charges
- customers
- invoices
- payouts

Total: 18.2M rows, all matching. Checked with scripts/verify_counts.sh.

Not done:
- refunds. Stuck on a table lock. I think recon-nightly holds it. Not confirmed.

Plan:
- Retry refunds at 02:15 UTC, after recon-nightly ends at 02:00 UTC.
- Expect finish by 03:00 UTC.

Nothing needed from you.
