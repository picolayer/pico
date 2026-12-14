Please choose option A, B, or C before about 2026-12-13, when the staging database disk fills. The disk is at 97%, with 485 of 500 GB used. At about 2.5 GB a day, it fills in about 6 days. When full, staging stops accepting writes.

| Option | Frees | Added monthly cost | Work | Reversible |
|---|---|---|---|---|
| A: Grow disk to 1 TB | 500 GB | $180 | Not estimated | No, the disk cannot be shrunk |
| B: Delete audit logs older than 90 days | 210 GB | $0 | Not estimated | No, deleted logs cannot be recovered |
| C: Move audit logs older than 90 days to S3, then delete them from the database | 210 GB | About $5 | About 2 hours | Yes, logs can be restored from S3 |

I recommend C. It frees the same space as B and keeps the logs. At 2.5 GB a day, C gives about 84 days of room, and A gives about 200 days.

Not verified: restoring logs from S3 has not been tested. Before I delete any rows, I would restore a sample from S3 and confirm it matches.

Reply with A, B, or C to tell me which option to start.
