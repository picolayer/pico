**Subject: Staging database disk is almost full. Your choice is needed.**

I found a problem on the staging database disk. The disk uses 485 of 500 GB, which is 97%. The disk grows about 2.5 GB each day. At this rate, the disk is full in about 6 days. When the disk is full, staging cannot write new data.

Please choose one option. Reply with A, B, or C.

**Option A: Increase the disk to 1 TB.**
- It adds 500 GB.
- It costs $180 more each month.
- You cannot reduce the disk size later.

**Option B: Delete audit logs older than 90 days.**
- Caution: Do not choose this option if you might need the logs. Deleted logs cannot be recovered.
- It adds 210 GB.
- It has no cost.

**Option C: Move audit logs older than 90 days to S3. Then delete them from the database.**
- It adds 210 GB, which is about 3 months of growth.
- It costs about $5 each month and about 2 hours of work.
- You can restore the logs from S3.

I recommend Option C. It keeps the logs and costs little. Please reply before the disk is full, in about 6 days.
