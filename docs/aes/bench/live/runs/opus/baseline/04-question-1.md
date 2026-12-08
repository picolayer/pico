**Staging database disk is 97% full and will stop accepting writes in about 6 days. I need you to pick a fix.**

It's at 485 of 500 GB and growing about 2.5 GB a day.

**Options:**

| | Frees | Cost | Reversible? |
|---|---|---|---|
| **A. Grow disk to 1 TB** | 500 GB | +$180/month | No, the disk can't be shrunk back |
| **B. Delete audit logs older than 90 days** | 210 GB | Free | No, the logs are gone for good |
| **C. Archive those logs to S3, then delete from the DB** | 210 GB | ~$5/month + ~2 hours of work | Yes, the logs can be restored from S3 |

**My recommendation is C.** It frees the same space as B but keeps the logs recoverable, and it costs far less than A. The 210 GB buys about 3 months at the current growth rate, so we'll need a longer-term plan before then, such as running this archive on a schedule.

If you approve C, I'll start today so there's plenty of margin before the disk fills. Just reply with A, B, or C.
