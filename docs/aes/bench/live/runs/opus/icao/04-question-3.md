**MESSAGE 1 OF 3**
**TO USER, FROM CLAUDE, STAGING DATABASE DISK**
Disk usage 97 percent: 485 GB of 500 GB.
Growth 2.5 GB per day. Disk full in 6 days, approximately 13 DEC 2026.
When full, staging stops accepting writes.

**MESSAGE 2 OF 3**
**TO USER, FROM CLAUDE, OPTIONS**
OPTION A: Grow disk to 1 TB. Frees 500 GB. Cost plus 180 USD per month. Disk cannot be shrunk back.
OPTION B: Delete audit logs older than 90 days. Frees 210 GB. Cost 0 USD. Cannot be undone.
OPTION C: Move audit logs older than 90 days to S3, then delete from database. Frees 210 GB, approximately 3 months of growth. Cost approximately 5 USD per month and 2 hours of work. Logs can be restored from S3.

**MESSAGE 3 OF 3**
**TO USER, FROM CLAUDE, DECISION REQUEST**
I recommend OPTION C.
REQUEST decision: A, B or C.
No action until you reply.
