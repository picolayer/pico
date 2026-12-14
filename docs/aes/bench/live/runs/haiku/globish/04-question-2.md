**Staging database disk: your decision needed**

The staging database disk is almost full. It uses 485 GB of 500 GB (97%).

The disk grows about 2.5 GB each day. It will be full in about 6 days. When it is full, staging stops saving new data. Please choose an option within 6 days.

**Option A: Grow the disk**
- Grow the disk to 1,000 GB.
- Frees 500 GB.
- Costs $180 more each month.
- You cannot shrink the disk later.

**Option B: Delete old audit logs**
- Delete audit logs older than 90 days.
- Frees 210 GB.
- Costs nothing.
- You cannot undo this. The logs are gone.

**Option C: Move old audit logs to Amazon S3, then delete them from the database**
- Copy audit logs older than 90 days to Amazon S3. Then delete them from the database.
- Frees 210 GB. This covers about 3 months of growth.
- Costs about $5 each month. Takes about 2 hours of work.
- You can restore the logs from Amazon S3.

**My recommendation is Option C.** It frees the same space as Option B. It keeps the logs, and it costs very little.

Which option do you want? Please reply with A, B, or C.
