USER, CLAUDE. STAGING DATABASE DISK, REQUEST DECISION.

Disk 485 GB of 500 GB used, 97 PERCENT. Growth 2.5 GB per day. Full in 6 days, then staging stops accepting writes.

OPTION A: grow disk to 1 TB. Frees 500 GB. Cost USD 180 per month more. Disk cannot be shrunk.

OPTION B: delete audit logs older than 90 days. Frees 210 GB. No cost. Cannot be undone.

OPTION C: move audit logs older than 90 days to S3, then delete from database. Frees 210 GB, about 3 months of growth. Cost about USD 5 per month, 2 hours of work. Logs restorable from S3.

I RECOMMEND OPTION C.

REQUEST SAY CHOICE: A, B or C.
