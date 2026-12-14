Hi User,

While monitoring staging, I found that the staging database disk is almost full. It's at 97% (485 of 500 GB) and growing about 2.5 GB a day. At that rate it will be full in about 6 days. When it fills, staging will stop accepting writes.

There are three ways to handle this:

**A. Grow the disk to 1 TB**
- Frees 500 GB
- Costs $180/month more
- Cannot be undone. The disk can't be shrunk back later.

**B. Delete audit logs older than 90 days**
- Frees 210 GB
- Free
- Cannot be undone. The logs are gone.

**C. Move audit logs older than 90 days to S3, then delete them from the database**
- Frees 210 GB, about 3 months of growth
- Costs about $5/month, plus roughly 2 hours of work
- Reversible. The logs can be restored from S3.

I'd recommend **C**. It fixes the space problem at almost no cost and keeps the audit history recoverable. A is an expensive, permanent change to solve a problem that is mostly about old logs. B throws away audit data permanently.

Which option would you like me to proceed with? If you pick C, I'll start by confirming the S3 bucket and retention settings before I move anything.
