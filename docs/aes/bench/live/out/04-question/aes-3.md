The staging database disk needs a decision this week: it is at 97% (485 of 500 GB) and fills in about 6 days. It grows about 2.5 GB a day. When the disk is full, staging stops accepting writes.

| Option | Frees | Cost | Undo |
|---|---|---|---|
| A: grow the disk to 1 TB | 500 GB | $180 a month more | No, the disk cannot shrink back |
| B: delete audit logs older than 90 days | 210 GB | Free | No, the logs are gone |
| C: move audit logs older than 90 days to S3, then delete them from the database | 210 GB | About $5 a month and 2 hours of work | Yes, restore the logs from S3 |

I recommend C. It costs almost nothing and keeps the logs restorable. It buys about 3 months of growth, so the disk question returns around March 2027.

Should I start C today, or do you prefer A or B?
