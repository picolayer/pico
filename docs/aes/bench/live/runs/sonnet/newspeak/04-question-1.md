Staging datadisk doubleplusfull. 485 of 500 GB used, 97%. Growth 2.5 GB daily. Disk full in 6 days. Disk full, staging writes stop.

Choose one:

**A. Growdisk to 1 TB.** Frees 500 GB. Costs $180 monthly more. Disk cannot unGrow.

**B. Delete auditlogs older than 90 days.** Frees 210 GB. Costs nothing. Delete cannot be unDone.

**C. Move auditlogs older than 90 days to S3, then delete from database.** Frees 210 GB, 3 months of growth. Costs $5 monthly and 2 hours work. Logs restoreful from S3.

I pick C. A costs plus and cannot unGrow. B loses logs forever. C goodest.

Say A, B or C. I do it then.
