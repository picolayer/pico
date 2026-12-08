**Where things are:** 4 of the 5 tables are now on pay-v2.

- **Complete:** charges, customers, invoices and payouts. Their row counts are the same as on pay-old (18.2M rows in all). I made a check of this with `scripts/verify_counts.sh`.
- **Not complete:** refunds. The migration is not able to go on till it gets a lock on that table. I have the idea that the nightly job `recon-nightly` is keeping the lock, but I have not made certain of this. That job goes on till 02:00 UTC.

**Next:** I will make another attempt at refunds at 02:15 UTC. It will probably be complete by 03:00 UTC.

There is nothing you have to do.
