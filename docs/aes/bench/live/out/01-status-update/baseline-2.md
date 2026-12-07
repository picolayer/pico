**Payments migration: 4 of 5 tables done.**

| Table | Status |
|---|---|
| charges | ✅ done |
| customers | ✅ done |
| invoices | ✅ done |
| payouts | ✅ done |
| refunds | ⏳ waiting for a table lock |

- **Verified:** row counts on pay-v2 match pay-old for all four finished tables (18.2M rows total), checked with `scripts/verify_counts.sh`.
- **Blocked:** I think `recon-nightly` holds the lock on refunds. That job runs until 02:00 UTC. I haven't confirmed this yet.
- **Next:** I'll retry refunds at 02:15 UTC and expect to finish by 03:00 UTC.

You don't need to do anything.
