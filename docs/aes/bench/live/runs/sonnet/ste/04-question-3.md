The staging database disk is at 97% (485 GB of 500 GB). It grows about 2.5 GB each day, so it will be full in about 6 days. When the disk is full, staging stops accepting writes. Please choose one of these options:

**Option A: Increase the disk size to 1 TB.**
- This adds 500 GB.
- It costs $180 more each month.
- You cannot make the disk smaller again.

**Option B: Delete audit logs older than 90 days.**
- This frees 210 GB.
- It costs nothing.
- You cannot undo it.

**Option C: Move audit logs older than 90 days to S3, then delete them from the database.**
- This frees 210 GB, which is about 3 months of growth.
- It costs about $5 each month and takes about 2 hours of work.
- You can restore the logs from S3.

I recommend Option C. It costs little and it keeps the logs. Option A costs more and you cannot reverse it. Option B deletes the logs for good. Option C gives about 3 months, so we must plan a long-term fix later.

Tell me which option you want. I will not start until you answer.
