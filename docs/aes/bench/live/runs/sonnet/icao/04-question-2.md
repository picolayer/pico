USER, CLAUDE AGENT, STAGING DATABASE DISK.

Disk 97 percent, 485 of 500 GB. Growth 2.5 GB per day. Full in 6 days. Staging stops accepting writes when full.

OPTION A: Grow disk to 1 TB. Frees 500 GB. Cost 180 USD per month. Cannot be shrunk.

OPTION B: Delete audit logs older than 90 days. Frees 210 GB. Cost zero. Cannot be undone.

OPTION C: Move audit logs older than 90 days to S3, then delete from database. Frees 210 GB, about 3 months of growth. Cost about 5 USD per month. Work 2 hours. Logs restorable from S3.

I RECOMMEND OPTION C.

REQUEST your choice: A, B or C.
