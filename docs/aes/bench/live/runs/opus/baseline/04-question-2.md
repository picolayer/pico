**Staging database disk is nearly full: I need a decision this week**

The disk is at 97% (485 of 500 GB) and grows about 2.5 GB a day, so it will be full in about 6 days, around **Dec 13**. When it fills, staging stops accepting writes.

**Options**

| | Frees | Cost | Reversible? |
|---|---|---|---|
| **A. Grow disk to 1 TB** | 500 GB | +$180/month | No. The disk can't be shrunk back. |
| **B. Delete audit logs older than 90 days** | 210 GB | Free | No. The logs are gone for good. |
| **C. Archive those logs to S3, then delete them from the DB** | 210 GB | ~$5/month + ~2 hours of work | Yes. The logs can be restored from S3. |

**I recommend C.** It frees the same space as B but keeps the logs, and it costs far less than A without a permanent commitment.

C only buys about 3 months at the current growth rate. After that we'll need either a recurring archive job or a bigger disk.

**Which option do you want?** If it's C, I can start today and finish well before the deadline.
