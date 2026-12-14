The staging database disk is almost full. It is at 97% (485 of 500 GB) and grows about 2.5 GB each day. The disk will be full in about 6 days. When it is full, staging will not accept writes.

Please choose one option:

**Option A: Increase the disk to 1 TB.**
- This adds 500 GB of space.
- It costs $180 more each month.
- You cannot make the disk smaller again.

**Option B: Delete audit logs older than 90 days.**
- This frees 210 GB.
- It costs nothing.
- You cannot undo it, so you cannot restore the logs.

**Option C: Move audit logs older than 90 days to S3, then delete them from the database.**
- This frees 210 GB, which is about 3 months of growth.
- It costs about $5 a month and 2 hours of work.
- You can restore the logs from S3.

I recommend option C. It keeps the logs and its cost is low. It gives you 3 months to make a long-term plan.

Tell me which option you want. I will start when I get your answer.
