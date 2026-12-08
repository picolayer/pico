Staging has a problem with its database disk. It is 97% full (485 of 500 GB) and takes on about 2.5 GB more every day. In about 6 days it will be full, and then staging will stop taking new data.

I see three ways out:

**A. Make the disk bigger, to 1 TB.**
- This gives 500 GB more room.
- It adds $180 a month to the price.
- The disk may not be made smaller again later.

**B. Take out the audit logs older than 90 days.**
- This gives 210 GB of room and is free.
- It may not be put back. The logs will be gone for good.

**C. Put the audit logs older than 90 days in S3, then take them out of the database.**
- This gives the same 210 GB, which is about 3 months of growth.
- The price is about $5 a month and about 2 hours of work.
- The logs may be got back from S3 at any time.

I would take C. It is cheap, it keeps the logs, and it gives us time. But 210 GB will keep us going for only about 3 months, so we will have the same problem again after that.

Which one do you say? We have about 6 days, so I would like your answer soon.
