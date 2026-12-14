Four of the five tables are done: charges, customers, invoices, and payouts. They are now in pay-v2. I made a count of the rows in each, and the counts are the same as in pay-old. Together that is 18.2M rows. I made the count with scripts/verify_counts.sh.

The fifth table, refunds, is waiting for a table lock. I think the nightly job recon-nightly has this lock. That job runs until 02:00 UTC. I am not sure yet. This is only my idea.

My plan is to make a new try for refunds at 02:15 UTC. I think the move will be done by 03:00 UTC.

You do not need to do anything now. I will tell you if the plan changes.
