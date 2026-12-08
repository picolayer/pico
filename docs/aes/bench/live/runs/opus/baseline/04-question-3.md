**Staging database disk is 97% full, about 6 days until writes stop. I need you to pick a fix.**

The disk is at 485 of 500 GB and grows about 2.5 GB a day. When it fills, staging stops accepting writes.

**Options:**

| | Frees | Cost | Reversible? |
|---|---|---|---|
| **A. Grow disk to 1 TB** | 500 GB (~6 months) | +$180/month | No, the disk can't be shrunk back |
| **B. Delete audit logs older than 90 days** | 210 GB (~3 months) | Free | No, the logs are gone for good |
| **C. Archive those logs to S3, then delete from the DB** | 210 GB (~3 months) | ~$5/month + ~2 hours of work | Yes, the logs can be restored from S3 |

**I recommend C.** It frees the same space as B, but nothing is lost, and it costs far less than A with no permanent commitment. The trade-off is that it buys about 3 months, not a permanent fix. We'd need to make the archiving a recurring job or revisit disk size before then.

**Can you reply with A, B, or C?** If it's C, I can start today, well within the 6-day window.
