**Staging database disk: decision needed within about 6 days**

The staging database disk has reached 97% (485 of 500 GB) and grows about 2.5 GB a day. At that rate it fills in roughly 6 days, and then staging stops accepting writes.

**Options:**

| | Frees | Cost | Reversible? |
|---|---|---|---|
| **A.** Grow disk to 1 TB | 500 GB | +$180/month | No, we can't shrink the disk back later |
| **B.** Delete audit logs older than 90 days | 210 GB | Free | No, the deleted logs stay gone |
| **C.** Move audit logs older than 90 days to S3, then delete them from the DB | 210 GB (~3 months of growth) | ~$5/month + ~2 hours of work | Yes, we can restore logs from S3 |

**I recommend C.** It buys about 3 months for almost no money and keeps the old logs recoverable. The trade-off: it takes about 2 hours of work, and we'll face the same disk question again in about 3 months. By then we could set up a recurring archive job so the problem doesn't come back.

**Which option do you want?** If you choose C, I'd like to start today so we keep a few days of buffer in case something goes wrong.
