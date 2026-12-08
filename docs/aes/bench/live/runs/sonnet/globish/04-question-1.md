The staging database disk is almost full, and I need you to choose a fix.

**The problem**
- The disk is at 97%. It holds 485 GB of 500 GB.
- It grows about 2.5 GB each day.
- In about 6 days, the disk will be full.
- When the disk is full, staging will stop accepting writes.

**Your options**

**Option A: Make the disk bigger, 1 TB.**
- This adds 500 GB of space.
- It costs $180 more each month.
- You cannot make the disk smaller later.

**Option B: Delete audit logs older than 90 days.**
- This gives back 210 GB.
- It costs nothing.
- You cannot undo it. The logs are gone for good.

**Option C: Copy audit logs older than 90 days to S3, then delete them from the database.**
- This gives back 210 GB. That is about 3 months of growth.
- It costs about $5 each month, and about 2 hours of work.
- You can restore the logs from S3 later.

**My advice: Option C.**
- It is cheap, and it keeps the old logs safe.
- Option B cannot be undone, so it has more risk.
- Option A costs more every month and cannot be reversed.
- Option C gives us about 3 months. In that time, we can plan a longer-term fix.

Which option do you want me to do? If you choose C, I will start now. I will tell you when the copy is done and checked, before I delete anything from the database.
