**Four of five tables are done. The last one, refunds, should finish by 03:00 UTC. You don't need to do anything.**

| Table | Status |
|---|---|
| charges | Done |
| customers | Done |
| invoices | Done |
| payouts | Done |
| refunds | Waiting |

**The four finished tables:** Their row counts match pay-old. That is 18.2 million rows in total. I checked them with `scripts/verify_counts.sh`.

**refunds:** The move is waiting for a lock on the table. I think the nightly job `recon-nightly` holds the lock, but I haven't confirmed that. The job runs until 02:00 UTC.

**Next step:** I will retry refunds at 02:15 UTC. I expect it to finish by 03:00 UTC.
