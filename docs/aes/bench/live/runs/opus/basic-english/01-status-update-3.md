**4 of 5 tables are done. Only refunds is still to go.**

- **Done:** charges, customers, invoices, payouts. The row counts on pay-v2 are the same as on pay-old for all four (18.2M rows in all). I made the test with `scripts/verify_counts.sh`.
- **Not done:** refunds. The migration is kept back till it gets a table lock. My belief is that the nightly job `recon-nightly` has the lock. That job keeps going till 02:00 UTC. I have not made certain of this.

**Next:** I will have another go at refunds at 02:15 UTC. It will probably be done by 03:00 UTC.

There is nothing for you to do.
