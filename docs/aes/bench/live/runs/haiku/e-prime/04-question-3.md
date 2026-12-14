Staging needs a storage decision within about six days.

I found the staging database disk at 97% use: 485 of 500 GB. It grows about 2.5 GB each day, so it fills in roughly six days. When it fills, staging stops accepting writes.

You have three options:

**A. Grow the disk to 1 TB.** This frees 500 GB and adds $180 each month. You cannot shrink the disk later.

**B. Delete audit logs older than 90 days.** This frees 210 GB at no cost. Deletion cannot undo.

**C. Move audit logs older than 90 days to S3, then delete them from the database.** This frees 210 GB, which covers about three months of growth. It adds about $5 each month and takes roughly 2 hours of work. You can restore the logs from S3.

I recommend option C. It frees space at low cost and keeps the logs recoverable. Reply with A, B, or C, and I will proceed.
