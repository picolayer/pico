**Staging database disk is 97% full and will fill in about 6 days.**

485 of 500 GB used, growing about 2.5 GB a day. When the disk is full, staging stops accepting writes.

| | Option | Frees | Cost | Undo |
|---|---|---|---|---|
| **A** | Grow disk to 1 TB | 500 GB | +$180/mo | Can't shrink back |
| **B** | Delete audit logs older than 90 days | 210 GB | Free | None: logs are gone |
| **C** ✓ | Move audit logs older than 90 days to S3, then delete them from the DB | 210 GB | ~$5/mo, ~2 h work | Restore from S3 |

**I recommend C.** It is almost as cheap as B, and the logs can be restored. It buys about 3 months. After that we will need a recurring archive job or a larger disk.

Reply **A**, **B**, or **C**. If you pick C, I'll start now and finish well before the deadline.
