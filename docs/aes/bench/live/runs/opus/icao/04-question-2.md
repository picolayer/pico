**MESSAGE 1 OF 2**
USER, CLAUDE, STAGING DATABASE DISK.
Disk usage 97%, 485 of 500 GB.
Growth 2.5 GB per day. Disk full in 6 days, approximately 13 December 2026 UTC.
When disk is full, staging stops accepting writes.

**MESSAGE 2 OF 2**
USER, CLAUDE, DISK OPTIONS.
OPTION A: Grow disk to 1 TB. Frees 500 GB. Cost plus 180 USD per month. Disk cannot shrink back.
OPTION B: Delete audit logs older than 90 days. Frees 210 GB. No cost. Cannot be undone.
OPTION C: Move audit logs older than 90 days to S3, then delete them from database. Frees 210 GB, approximately 3 months of growth. Cost approximately 5 USD per month. Work 2 hours. Logs can be restored from S3.

RECOMMEND OPTION C.
REQUEST your decision: A, B or C.
