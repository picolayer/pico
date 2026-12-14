I need you to choose how to free space on the staging database disk, which fills in about 6 days. The disk is at 97% (485 of 500 GB) and grows about 2.5 GB per day. When it fills, staging stops accepting writes.

| Option | Space freed | Added cost | Time to apply | Reversible |
|---|---|---|---|---|
| A: Grow disk to 1 TB | 500 GB | $180 per month | Not stated in my notes | No, the disk cannot be shrunk |
| B: Delete audit logs older than 90 days | 210 GB | $0 | Not stated in my notes | No, deleted logs cannot be recovered |
| C: Move audit logs older than 90 days to Amazon S3, then delete them from the database | 210 GB | About $5 per month | About 2 hours | Yes, logs can be restored from S3 |

I recommend option C. It frees about 3 months of growth, keeps the audit logs, and costs about $5 per month. Option A costs the most and cannot be undone. Option B frees the same space as C but permanently removes the audit logs.

Reply with A, B, or C. I will not change the staging database until you choose.
