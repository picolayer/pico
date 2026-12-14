Staging's database disk reached 97% (485 of 500 GB) and grows about 2.5 GB a day. At that rate it fills in about 6 days, and staging then stops accepting writes. Please choose how to free space.

**Option A: Grow the disk to 1 TB.** This adds 500 GB and costs $180 more per month. We cannot shrink the disk afterward.

**Option B: Delete audit logs older than 90 days.** This frees 210 GB at no cost, but we cannot undo it.

**Option C: Move audit logs older than 90 days to S3, then delete them from the database.** This frees the same 210 GB, about 3 months of growth. It costs roughly $5 a month and about 2 hours of work. We can restore the logs from S3 later.

I would pick C. It costs little, keeps the logs, and buys about 3 months. It does delay the problem rather than end it, so we would need to revisit disk size or retention before then.

Which option should I go with?
