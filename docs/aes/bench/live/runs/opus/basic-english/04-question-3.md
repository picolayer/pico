**The staging database disk is 97% full (485 of 500 GB) and has about 6 days before it is full.**

It goes up by about 2.5 GB a day. When it is full, staging will not take any more writes.

I see three ways:

- **A. Make the disk bigger, to 1 TB.** This gives 500 GB more room. The cost is $180 more a month. There is no way to make the disk smaller again.
- **B. Take out audit logs older than 90 days.** This gives back 210 GB, at no cost. There is no way to get the logs back.
- **C. Put audit logs older than 90 days into S3, then take them out of the database.** This gives back 210 GB, about 3 months of growth. The cost is about $5 a month and 2 hours of work. We may get the logs back from S3 at any time.

I would take C. The cost is low, and we keep the logs. In about 3 months we will have the same question again.

Which way do you say? I will do nothing till I get your answer.
