I found a disk problem on staging. The staging database disk uses 485 of 500 GB (97%). It grows about 2.5 GB a day, so it will fill in about 6 days. When it fills, staging stops accepting writes.

You need to choose one of three fixes:

**A. Grow the disk to 1 TB.**
- Frees 500 GB.
- Adds $180 a month.
- You cannot shrink the disk later.

**B. Delete audit logs older than 90 days.**
- Frees 210 GB.
- Costs nothing.
- You cannot undo the deletion.

**C. Move audit logs older than 90 days to S3, then delete them from the database.**
- Frees 210 GB, which covers about 3 months of growth.
- Costs about $5 a month and about 2 hours of work.
- You can restore the logs from S3.

I recommend C. It frees the same space as B, keeps the logs recoverable, and costs far less than A. Which option do you want me to carry out?
