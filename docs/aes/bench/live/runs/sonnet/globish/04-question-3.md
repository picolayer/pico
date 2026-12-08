The staging database disk is almost full. It holds 485 GB of 500 GB (97%). It grows about 2.5 GB each day, so it will be full in about 6 days. When it is full, staging will stop accepting writes.

I see three options:

**Option A: Make the disk bigger, to 1 TB.**
- This adds 500 GB of space.
- It costs $180 more each month.
- We cannot make the disk smaller later.

**Option B: Delete audit logs older than 90 days.**
- This frees 210 GB.
- It costs nothing.
- We cannot undo it.

**Option C: Copy audit logs older than 90 days to S3, then delete them from the database.**
- This frees 210 GB. That is about 3 months of growth.
- It costs about $5 each month and 2 hours of work.
- We can restore the logs from S3 later.

I would pick option C. It gives the same space as option B, and we keep the logs. It also costs much less than option A. Option A gives more time, but the cost stays and we cannot reverse it.

Which option do you want me to do? I need your choice soon, because we have about 6 days.
