Staging database disk: 97% full. 485 of 500 GB used. Grows 2.5 GB each day. Full in 6 days. When full, staging stops writing.

Choose one:

A: Grow disk to 1 TB. Frees 500 GB. Costs $180 more each month. Cannot shrink back.

B: Delete audit logs older than 90 days. Frees 210 GB. Costs nothing. Cannot undo.

C: Move audit logs older than 90 days to S3. Then delete them from database. Frees 210 GB, which is 3 months growth. Costs $5 each month. Takes 2 hours work. Logs can restore from S3.

I pick C.

Reply A, B, or C.
