Four of the 5 tables are on pay-v2, and I expect to finish the fifth, refunds, by 03:00 UTC.

The four finished tables are charges, customers, invoices and payouts. Their row counts match pay-old, with 18.2M rows in total. I checked this with `scripts/verify_counts.sh`.

The refunds migration is waiting for a table lock. I think the nightly job `recon-nightly` holds the lock, because that job runs until 02:00 UTC. Not confirmed: I have not checked which process holds the lock. I will retry refunds at 02:15 UTC, after that job ends.

You do not need to do anything.
