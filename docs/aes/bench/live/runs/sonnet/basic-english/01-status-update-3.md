Four of the 5 tables are done. One is still waiting.

**Done:** charges, customers, invoices and payouts are now on pay-v2. The row counts match pay-old on all four (18.2M rows in all). I checked this with scripts/verify_counts.sh.

**Waiting:** refunds. The migration cannot get a table lock. I think the nightly job recon-nightly has the lock, as it runs until 02:00 UTC, but I have not confirmed this.

**Next:** I will try refunds again at 02:15 UTC. I expect the whole migration to be finished by 03:00 UTC.

There is nothing you need to do now.
