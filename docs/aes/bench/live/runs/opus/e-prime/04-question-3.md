# Staging DB disk at 97%: fills in about 6 days

The staging database disk holds 485 of 500 GB and grows about 2.5 GB a day. When it fills, staging stops accepting writes. I need you to pick one of these options:

**A. Grow the disk to 1 TB**
- Frees 500 GB, about 200 days of growth.
- Adds $180 a month.
- We can't shrink the disk back afterward.

**B. Delete audit logs older than 90 days**
- Frees 210 GB, about 3 months of growth.
- Costs nothing.
- We can't get those logs back.

**C. Copy audit logs older than 90 days to S3, then delete them from the database** (my recommendation)
- Frees 210 GB, about 3 months of growth.
- Costs about $5 a month and 2 hours of work.
- We can restore the logs from S3 if anyone needs them.

I'd choose C. It frees as much space as B for little money, and we keep the logs. B and C don't slow the growth, so we'd hit this limit again in about 3 months. I can also set up a recurring job to keep moving old logs to S3.

Which option do you want? If you pick C, I'll start today, well before the 6-day deadline.
