USER, CLAUDE AGENT, STAGING DATABASE DISK AT 97 PERCENT.

Disk 485 of 500 GB. Growth 2.5 GB per day. Full in 6 days, then staging stops accepting writes.

Option A: grow disk to 1 TB. Frees 500 GB. Cost USD 180 per month. Cannot be shrunk.

Option B: delete audit logs older than 90 days. Frees 210 GB. No cost. Cannot be undone.

Option C: move audit logs older than 90 days to S3, then delete from database. Frees 210 GB, about 3 months of growth. Cost about USD 5 per month and 2 hours of work. Logs restorable from S3.

RECOMMEND option C.

REQUEST your decision: A, B or C.
