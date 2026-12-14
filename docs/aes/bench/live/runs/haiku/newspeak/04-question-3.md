**Doubleplus ungood news.** Stage database disk: 485 of 500 GB used. Grows 2.5 GB each day. Full in 6 days. When full, stage stops write.

Choose one:

**A:** Grow disk to 1 TB. Frees 500 GB. Costs 180 dollars more each month. Cannot shrink back.

**B:** Delete audit logs older than 90 days. Frees 210 GB. Costs nothing. Cannot undo.

**C:** Move audit logs older than 90 days to S3. Then delete them from database. Frees 210 GB. Costs 5 dollars each month. Takes 2 hours work. Logs can restore from S3.

Me: C is goodest.

Reply A, B, or C.
