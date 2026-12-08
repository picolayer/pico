I recommend option C: move audit logs older than 90 days to S3, then delete them from the staging database. Please confirm, because the other options differ in cost and in whether you can undo them.

The staging database disk is at 97% (485 of 500 GB) and grows about 2.5 GB a day. It will be full in about 6 days, and staging then stops accepting writes.

| Option | Frees | Cost | Can you undo it? |
|---|---|---|---|
| A: grow the disk to 1 TB | 500 GB | $180 a month more | No, the disk cannot be shrunk back |
| B: delete audit logs older than 90 days | 210 GB | Free | No, the logs are gone |
| C: move those logs to S3, then delete them from the database | 210 GB | About $5 a month and 2 hours of work | Yes, you can restore the logs from S3 |

Option C frees about 3 months of growth, so the problem comes back after that. Option A buys far more room but adds a permanent cost. Option B gives the same space as C, but you could never recover the logs.

Do you want me to start option C now?
