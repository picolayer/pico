**Stagingdb diskfull soon. Userchoice needed.**

Stagingdb disk: 97% full (485 of 500 GB). Grows 2.5 GB daywise. Full in 6 days. When full, staging unaccepts writes.

**Choices:**

- **A: Diskgrow to 1 TB.** Frees 500 GB. Costs $180 monthwise more. Unshrinkable.
- **B: Delete auditlogs older than 90 days.** Frees 210 GB. Costfree. Unundoable.
- **C: Move auditlogs older than 90 days to S3, then delete from db.** Frees 210 GB (3 months growth). Costs $5 monthwise and 2 hours work. Logs restoreful from S3.

I choose **C**: plusgood space, unbig cost, logs unlost.

Which choice you want? A, B, or C? 6 days remain.
