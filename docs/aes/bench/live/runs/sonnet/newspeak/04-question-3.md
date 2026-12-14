**Stagedisk doubleplusfull. Choose now.**

Fact: Stagedisk is 485 of 500 GB (97%). It grows 2.5 GB daily. It is full in 6 days. Full stagedisk means stage writes stop.

Choices:
- **A:** Grow disk to 1 TB. Frees 500 GB. Costs $180 monthly more. Disk cannot shrink back.
- **B:** Delete auditlogs older than 90 days. Frees 210 GB. Costs $0. Cannot undo. Logs gone forever.
- **C:** Move auditlogs older than 90 days to S3, then delete them from db. Frees 210 GB, which is 3 months of growth. Costs $5 monthly and 2 hours work. Logs restoreful from S3.

I pick C. It is cheap and keeps logs. B is unundoable. A costs plus and cannot unmake.

Say A, B, or C. I do it then.
