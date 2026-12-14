Stagedb disk full: 97%. 485 of 500 gigs used. Grows 2.5 gigs each day. Full in 6 days. When full, staging stops taking writes. Choose one now.

A: Grow disk to 1 terabyte. Frees 500 gigs. Costs 180 dollars more each month. Cannot shrink back.

B: Delete audit logs older than 90 days. Frees 210 gigs. Costs nothing. Cannot undo.

C: Move audit logs older than 90 days to S3. Then delete them from stagedb. Frees 210 gigs, about 3 months growth. Costs 5 dollars each month. Takes 2 hours work. Logs can be restored from S3.

I would choose C.

Reply A, B, or C.
