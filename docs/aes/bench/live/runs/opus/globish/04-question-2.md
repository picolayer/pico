**The staging database disk is almost full. Please choose what to do.**

**The facts:**
- The disk is at 97% (485 of 500 GB).
- It grows about 2.5 GB each day.
- At this rate, the disk is full in about **6 days**.
- When the disk is full, staging stops accepting writes.

**Option A: Make the disk bigger (1 TB)**
- This frees 500 GB.
- It costs $180 more each month.
- We cannot make the disk smaller again later.

**Option B: Delete audit logs older than 90 days**
- This frees 210 GB.
- It costs nothing.
- We cannot get the deleted logs back.

**Option C: Move audit logs older than 90 days to S3, then delete them from the database**
- This frees 210 GB. That is about 3 months of growth.
- It costs about $5 each month.
- It needs about 2 hours of work.
- We can get the logs back from S3 if we need them.

**My recommendation: Option C.** It costs little, and we keep the logs. It also gives us about 3 months to plan a long-term fix.

Which option do you want: A, B, or C? We have about 6 days, so I need your answer soon. When you choose, I can start the work.
