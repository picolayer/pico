**Decision needed: the staging database disk is almost full**

The staging database disk is at 97% (485 of 500 GB). It grows about 2.5 GB a day, so it will be full in about 6 days. When it is full, staging stops accepting writes.

**Your options**

| | Action | Space freed | Cost | Can you undo it? |
|---|---|---|---|---|
| A | Grow the disk to 1 TB | 500 GB | $180 more a month | No. The disk cannot shrink back. |
| B | Delete audit logs older than 90 days | 210 GB | Free | No. The logs are gone for good. |
| C | Move audit logs older than 90 days to S3 (Amazon's cloud storage), then delete them from the database | 210 GB | About $5 a month, plus 2 hours of work | Yes. We can restore the logs from S3. |

210 GB covers about 3 months of growth. Option A buys much more time, but it costs more and you cannot reverse it.

**My recommendation: option C**

It frees enough space for about 3 months, costs little, and keeps the logs. Option B is faster but loses the logs for good. Option A is a permanent cost increase for a problem that archiving can solve.

**What I need from you**

Tell me which option to take. If you choose C, I will start right away. I have 6 days, so there is time, but I would like to finish within the next day or two.
