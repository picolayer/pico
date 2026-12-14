I found a problem on staging. The database disk is almost full.

**Current state:**
- Used: 485 GB of 500 GB (97%).
- Growth: about 2.5 GB each day.
- The disk will be full in about 6 days.
- When it is full, staging stops saving new data.

**Your options:**

**Option A: Increase the disk to 1 TB.**
- Adds 500 GB.
- Costs $180 more each month.
- The disk cannot be made smaller later.

**Option B: Delete audit logs older than 90 days.**
- Adds 210 GB.
- Costs nothing.
- Deleted logs cannot be recovered.

**Option C: Move audit logs older than 90 days to Amazon S3 storage. Then delete them from the database.**
- Adds 210 GB, about 3 months of growth.
- Costs about $5 each month.
- Takes about 2 hours of work.
- You can restore the logs from S3 later.

**I suggest Option C.** It keeps your data and costs very little.

Which option do you want: A, B, or C?
