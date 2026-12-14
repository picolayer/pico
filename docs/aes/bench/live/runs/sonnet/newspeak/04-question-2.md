**Stagingdisk doubleplusfull soon.**

Facts:
- Disk 97% full: 485 of 500 GB.
- Growth 2.5 GB daily. Full in 6 days.
- Full disk means staging stops writes.

Three choices:

**A. Grow disk to 1 TB.**
- Frees 500 GB.
- Costs $180 monthly more.
- Disk cannot shrink after.

**B. Delete auditlogs older than 90 days.**
- Frees 210 GB.
- Costs nothing.
- Undo impossible. Logs gone.

**C. Move auditlogs older than 90 days to S3, then delete from database.**
- Frees 210 GB, about 3 months of growth.
- Costs about $5 monthly and 2 hours work.
- Logs restoreful from S3.

**I pick C.** It is cheapful, it keeps logs, and it is unfinal. B is unundoful. A costs plus and cannot unbe.

Tell me A, B or C. Time is 6 days, and C needs 2 hours, so choose soon.
