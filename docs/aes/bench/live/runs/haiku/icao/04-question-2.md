USER FROM AGENT. STAGING DATABASE DISK, ACTION REQUIRED.

REPORT: Disk 485 GB of 500 GB used (97%). Growth 2.5 GB per day. Full in about 6 days (about 2026-12-13). When full, staging stops accepting writes.

OPTION A: Grow disk to 1 TB. Frees 500 GB. Costs 180 USD per month. Cannot be shrunk back.

OPTION B: Delete audit logs older than 90 days. Frees 210 GB. No cost. Cannot be undone.

OPTION C: Move audit logs older than 90 days to S3, then delete them from database. Frees 210 GB. Costs about 5 USD per month. About 2 hours work. Logs restorable from S3.

RECOMMEND OPTION C.

REQUEST: CONFIRM OPTION A, B OR C. STANDBY, no action until CONFIRM.
