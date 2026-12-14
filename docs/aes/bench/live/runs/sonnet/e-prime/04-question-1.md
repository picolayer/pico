Staging's database disk has reached 97% (485 of 500 GB) and grows about 2.5 GB a day. At that rate it fills in about 6 days, and staging then stops accepting writes. Please choose how to free space.

**Option A: grow the disk to 1 TB.** This adds 500 GB of room and costs $180 more per month. You cannot shrink the disk afterward.

**Option B: delete audit logs older than 90 days.** This frees 210 GB at no cost, but you cannot undo it.

**Option C: move audit logs older than 90 days to S3, then delete them from the database.** This frees the same 210 GB (about 3 months of growth), costs about $5 a month, and takes about 2 hours of work. We can restore the logs from S3 later.

I would pick C. It buys the same room as B, keeps the logs recoverable, and avoids the permanent $180 monthly cost of A. Both B and C buy only about 3 months, so if growth continues, we may still need A eventually.

Which option should I go with?
