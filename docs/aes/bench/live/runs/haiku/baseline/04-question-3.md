Hi User,

While monitoring staging, I found that the staging database disk is almost full: 485 GB of 500 GB used (97%). It's growing about 2.5 GB a day, so it will be full in roughly 6 days. Once it fills, staging will stop accepting writes.

There are three ways to handle it:

**A. Grow the disk to 1 TB**
- Frees 500 GB
- Costs $180/month more
- Can't be undone: the disk can't be shrunk back later

**B. Delete audit logs older than 90 days**
- Frees 210 GB (about 3 months of growth)
- Free
- Can't be undone: the deleted logs are gone

**C. Move audit logs older than 90 days to S3, then delete them from the database**
- Frees 210 GB
- Costs about $5/month and about 2 hours of work
- The logs can be restored from S3 if you need them

I'd recommend **C**. It frees the same space as B without losing the audit history, and the ongoing cost is small. A is the most expensive option and only postpones the problem, since the disk still grows at 2.5 GB a day.

Which option would you like me to proceed with? If you choose C, I'll start by confirming the S3 bucket and retention settings before moving any data. I won't delete anything until the copy is verified.
