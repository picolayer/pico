Four of the 5 tables are now in pay-v2: charges, customers, invoices, and payouts. I put scripts/verify_counts.sh to work on them, and the number of rows in every one is the same as in pay-old (18.2M rows in all).

The last table, refunds, is not moving at present. It has to get a lock on the table, and it is not able to get one. My belief is that the night job recon-nightly is keeping the lock. That job goes on till 02:00 UTC. I have not made certain of this.

I will make a second attempt on refunds at 02:15 UTC, and my hope is that all will be done by 03:00 UTC. There is no work for you in this.
