Which option do you want for the staging database disk: A, B or C? I recommend C. The disk is at 97% (485 of 500 GB) and grows about 2.5 GB a day, so it will be full in about 6 days, around 2026-12-13. When the disk is full, staging stops accepting writes.

| Option | Space gained | Cost | Can be undone |
|---|---|---|---|
| A: grow the disk to 1 TB | 500 GB | $180 a month more | No, the disk cannot shrink back |
| B: delete audit logs older than 90 days | 210 GB | Free | No, the logs are gone |
| C: copy audit logs older than 90 days to S3, then delete them from the database | 210 GB | About $5 a month and 2 hours of my work | Yes, the logs can be restored from S3 |

I recommend C because it frees the same 210 GB as B but keeps the logs. That space lasts about 3 months at the current growth rate. A costs 36 times more each month, and you cannot reverse it. To finish before the disk fills, I need your answer within the next 4 days.
