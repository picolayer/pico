I need your decision on the staging database disk. It is 97% full: 485 of 500 gigabytes. It grows about 2.5 gigabytes each day, so it will be full in about 6 days. When it is full, staging stops accepting writes.

I see three options:

**Option A: grow the disk to 1 terabyte.**
- This adds 500 gigabytes of space.
- It costs $180 more each month.
- You cannot make the disk smaller later.

**Option B: delete audit logs older than 90 days.**
- This frees 210 gigabytes.
- It costs nothing.
- You cannot undo it. The logs are gone for good.

**Option C: move audit logs older than 90 days to S3, then delete them from the database.**
- This frees 210 gigabytes, about 3 months of growth.
- It costs about $5 each month and about 2 hours of work.
- You can restore the logs from S3 later.

I recommend option C. It gives you enough time, and it keeps the old logs. Option A costs more and you cannot reverse it. Option B loses data for good.

Which option do you want me to do? If you choose C, I will start now, because the work takes 2 hours and we have 6 days.
