Staging needs an answer from you.

The disk of the staging database is 97% full (485 of 500 GB). It takes on about 2.5 GB more every day, so it will be full in about 6 days. When it is full, staging will not take any writes.

There are three ways out:

**A. Make the disk bigger, to 1 TB.** This gives 500 GB more room. It will be $180 more a month, and the disk cannot be made smaller again.

**B. Take out the audit logs older than 90 days.** This gives 210 GB of room. It is free, but the logs cannot be put back.

**C. Put the audit logs older than 90 days in S3, then take them out of the database.** This gives 210 GB of room, about 3 months of growth. The price is about $5 a month and about 2 hours of work. The logs may be got back from S3 at any time.

My choice would be C. It gives us time for a small price, and nothing is gone for good. A will cost more every month and cannot be changed later. B cannot be put back.

Which do you say, A, B or C? Time is short, with about 6 days to go.
