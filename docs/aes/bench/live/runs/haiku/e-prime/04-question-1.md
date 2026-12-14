The staging database disk has used 485 of 500 GB (97%). It grows about 2.5 GB per day and reaches full capacity in about 6 days. Staging then stops accepting writes. Please choose one of these options.

**Option A: Grow the disk to 1 TB.**
- Adds 500 GB of space.
- Costs $180 more per month.
- You cannot shrink the disk later.

**Option B: Delete audit logs older than 90 days.**
- Frees 210 GB at no cost.
- Cannot undo the deletion.

**Option C: Move audit logs older than 90 days to S3, then delete them from the database.**
- Frees 210 GB, about 3 months of growth.
- Costs about $5 per month and roughly 2 hours of work.
- You can restore the logs from S3.

I recommend Option C. It frees the same space as Option B, keeps the logs recoverable, and costs far less than Option A. It also avoids the permanent step that Option A requires.

Which option do you want? I will proceed once you choose.
