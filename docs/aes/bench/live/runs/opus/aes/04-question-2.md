Which option do you want for the staging database disk: A, B or C? I recommend C. The disk is at 97% (485 of 500 GB) and grows about 2.5 GB a day, so it will be full in about 6 days, around 2026-12-13. When it is full, staging stops accepting writes.

| Option | Space freed | Cost | Can you undo it? |
|---|---|---|---|
| A: grow the disk to 1 TB | 500 GB | $180 a month more | No, the disk cannot shrink back |
| B: delete audit logs older than 90 days | 210 GB | Free | No, the logs are gone |
| C: move audit logs older than 90 days to S3, then delete them from the database | 210 GB | About $5 a month and 2 hours of work | Yes, you can restore the logs from S3 |

I recommend C because it costs little and keeps the logs. It frees about 3 months of growth. B frees the same space but deletes the logs for good. A gives the most room, but it adds $180 a month that you cannot remove later.

If you pick C, I need about 2 hours of the 6 days, so I should start soon. Which option should I do?
