**Staging DB disk is 97% full and will run out in about 6 days.**

485 of 500 GB used, growing about 2.5 GB/day. When the disk is full, staging stops accepting writes.

| | Frees | Cost | Undo |
|---|---|---|---|
| **A: Grow disk to 1 TB** | 500 GB | +$180/mo | ✗ The disk can't shrink back |
| **B: Delete audit logs older than 90 days** | 210 GB | Free | ✗ Logs are gone for good |
| **C: Move audit logs older than 90 days to S3, then delete them from the DB** ⭐ | 210 GB | ~$5/mo + 2h of my work | ✓ Logs can be restored from S3 |

**I'd pick C.** It's cheap, nothing is lost, and the 2 hours fit inside the 6 days. It frees about 3 months of growth, so in about 3 months we decide again: run the S3 move on a schedule, or grow the disk then.

Reply **A**, **B**, or **C**.
