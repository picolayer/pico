**Stagingdb diskfull. Choose action.**

Stagingdb disk 97% full (485 of 500 GB). Grows 2.5 GB daywise. Full in 6 days. Diskfull: staging unaccepts writes.

**Choices:**

- **A: Diskgrow to 1 TB.** Frees 500 GB. Costs $180 monthwise more. Unshrinkable.
- **B: Delete auditlogs older 90 days.** Frees 210 GB. Costfree. Undoable never.
- **C: Move auditlogs older 90 days to S3, then delete from db.** Frees 210 GB (3 months growth). Costs $5 monthwise, 2 hours work. Logs restoreful from S3.

**Recommend: C.** Cheapest restoreful choice. A costs plusmuch, forever. B unrestoreful.

Tell me A, B or C. Clock runs: 6 days.
