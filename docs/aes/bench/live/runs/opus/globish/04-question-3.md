**The staging database disk is almost full. I need you to choose a fix.**

**The problem:**
- The disk is at 97%. It uses 485 GB of 500 GB.
- It grows about 2.5 GB each day.
- At this rate, it will be full in about **6 days**.
- When the disk is full, staging will stop accepting writes.

**Your options:**

| Option | What it does | Space freed | Cost | Can we undo it? |
|---|---|---|---|---|
| **A** | Grow the disk to 1 TB | 500 GB | $180 more each month | No. We cannot make the disk smaller again. |
| **B** | Delete audit logs older than 90 days | 210 GB | Free | No. The logs are gone forever. |
| **C** | Move audit logs older than 90 days to S3, then delete them from the database | 210 GB (about 3 months of growth) | About $5 each month, plus 2 hours of work | Yes. We can restore the logs from S3. |

**My choice is C.** It frees the same space as B. It also keeps the old logs safe in S3. The cost is low. With C, we have about 3 months before we need to act again.

Please tell me which option you want: A, B, or C. We have about 6 days, so I would like to start soon.
