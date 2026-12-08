**Staging database disk: I need your choice in the next few days**

The staging database disk is **97% full**. It uses 485 GB of 500 GB. It grows about 2.5 GB each day. At this rate, the disk will be full in about **6 days**. When the disk is full, staging will stop accepting writes.

**Option A: Make the disk bigger (1 TB)**
- This adds 500 GB of space, about 200 days of growth.
- It costs $180 more each month.
- We cannot make the disk smaller again later.

**Option B: Delete audit logs older than 90 days**
- This frees 210 GB, about 3 months of growth.
- It costs nothing.
- We cannot undo this. The logs will be gone forever.

**Option C: Move audit logs older than 90 days to S3, then delete them from the database**
- This frees 210 GB, about 3 months of growth.
- It costs about $5 each month and about 2 hours of work.
- We can bring the logs back from S3 if we need them.

**I suggest Option C.** It frees the same space as Option B, but we keep the old logs. It also costs much less than Option A.

With B or C, the disk will become full again in about 3 months. So we will need a long-term plan.

Which option do you want? Please tell me in the next 2 or 3 days. Then I have time to do the work before the disk is full.
