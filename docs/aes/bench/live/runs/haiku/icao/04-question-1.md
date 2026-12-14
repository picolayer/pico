**TO:** USER
**FROM:** STAGING MONITOR AGENT
**SUBJECT:** STAGING DATABASE DISK 97 PERCENT, DECISION REQUIRED

REPORT: Disk 485 GB of 500 GB used. 15 GB free.
REPORT: Growth 2.5 GB per day. Full in 6 days.
REPORT: When full, staging stops accepting writes.

OPTION A: Grow disk to 1 TB. Frees 500 GB. USD 180 per month more. Cannot be shrunk back.
OPTION B: Delete audit logs older than 90 days. Frees 210 GB. No cost. Cannot be undone.
OPTION C: Move audit logs older than 90 days to S3, then delete them from the database. Frees 210 GB. USD 5 per month. About 2 hours work. Logs restorable from S3.

RECOMMEND OPTION C.
REQUEST: CONFIRM OPTION A, B OR C.
UNABLE to act until you confirm.
