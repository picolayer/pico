**USER, CLAUDE, STAGING DATABASE DISK**
Disk at 97 percent: 485 GB of 500 GB.
Growth 2.5 GB per day. Disk full in approximately 6 days, on 2026-12-13 UTC.
When full, staging stops accepting writes.

---

**USER, CLAUDE, OPTIONS**
A: Grow disk to 1 TB. Frees 500 GB. Cost 180 USD per month more. Disk cannot shrink back.
B: Delete audit logs older than 90 days. Frees 210 GB. Cost 0 USD. Cannot undo.
C: Move audit logs older than 90 days to S3, then delete them from database. Frees 210 GB, approximately 3 months of growth. Cost approximately 5 USD per month and 2 hours work. Logs can be restored from S3.

---

**USER, CLAUDE, REQUEST DECISION**
Recommend C: low cost, and the logs can be restored.
REQUEST option A, B or C.
No action until your reply.
