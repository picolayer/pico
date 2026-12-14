**Subject: Staging database disk will be full in about 6 days**

The staging database disk is 97% full. It uses 485 GB of 500 GB. The disk grows about 2.5 GB each day. When the disk is full, staging cannot write data.

You must choose one option. Here are the options.

**Option A: Grow the disk to 1 TB.** This adds 500 GB. It costs $180 more each month. You cannot shrink the disk again.

**Option B: Delete audit logs older than 90 days.** This frees 210 GB. It has no cost. Warning: You cannot undo the deletion. The deleted logs are lost.

**Option C: Move audit logs older than 90 days to S3, then delete them from the database.** This frees 210 GB, about 3 months of growth. It costs about $5 each month. It takes about 2 hours of work. You can restore the logs from S3.

I recommend Option C. It frees the same space as Option B, and you keep the logs.

Please reply with A, B, or C. I need your choice before the disk is full.
