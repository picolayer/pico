The staging database disk will be full in about 6 days, and I need you to pick a fix. When the disk fills, staging stops accepting writes.

The disk is at 97% (485 of 500 GB) and grows about 2.5 GB a day.

| Option | Frees | Cost | Work | Undo |
|---|---|---|---|---|
| A: Grow the disk to 1 TB | 500 GB | $180 a month more | Small | Cannot shrink the disk back |
| B: Delete audit logs older than 90 days | 210 GB | Free | Small | None, the logs are gone |
| C: Move audit logs older than 90 days to S3, then delete them from the database | 210 GB | About $5 a month | About 2 hours | Restore the logs from S3 |

I recommend **C**. It costs little, keeps the logs, and can be undone. It frees about 3 months of growth, so the disk question comes back around March 2027. A adds a permanent cost, and B loses data for good.

Do you want A, B or C? If you pick C, I will start today so it is done well before the disk fills.
