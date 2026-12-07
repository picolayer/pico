**Staging DB disk is 97% full and will stop accepting writes in about 6 days.**

It's at 485 of 500 GB and grows about 2.5 GB a day.

| | Frees | Cost | Undo |
|---|---|---|---|
| **A. Grow disk to 1 TB** | 500 GB | +$180/mo | Can't shrink back |
| **B. Delete audit logs older than 90 days** | 210 GB | Free | Logs gone for good |
| **C. Move those logs to S3, then delete from DB** ✅ | 210 GB (~3 months of growth) | ~$5/mo + 2h work | Restore from S3 |

**I'd pick C.** It costs almost nothing, nothing is lost, and it buys about 3 months. In that time we can set up automatic log rotation so this doesn't come back.

Reply **A**, **B**, or **C**. If C, I'll start now. It should be done well before the disk fills.
