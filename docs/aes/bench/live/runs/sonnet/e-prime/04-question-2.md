The staging database disk has reached 97% (485 of 500 GB) and grows about 2.5 GB a day. At that rate it fills in about 6 days, and staging then stops accepting writes. I need you to choose how to free space.

**Option A: grow the disk to 1 TB.** This adds 500 GB and costs $180 more per month. We cannot shrink the disk afterward.

**Option B: delete audit logs older than 90 days.** This frees 210 GB at no cost, but we cannot undo it.

**Option C: move audit logs older than 90 days to S3, then delete them from the database.** This frees 210 GB (about 3 months of growth), costs about $5 a month, and takes about 2 hours of work. We can restore the logs from S3 later.

I would pick C. It frees the same space as B, keeps the logs recoverable, and costs far less than A. It buys about 3 months, though, so growth will push us back to this decision unless we also address the underlying rate. A buys much more room but commits us to a permanent monthly cost.

Tell me which option you want, and I will start.
