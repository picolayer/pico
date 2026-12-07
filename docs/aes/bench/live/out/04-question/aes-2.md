Which fix should I apply to the staging database disk: A, B or C? I recommend C.

The disk is at 97% (485 of 500 GB) and grows about 2.5 GB a day. At that rate it fills around 2026-12-13, and then staging stops accepting writes.

| Option | Frees | Cost | Time it buys | Undo |
|---|---|---|---|---|
| A: grow the disk to 1 TB | 500 GB | $180 a month more | about 6 months | No: the disk cannot shrink back |
| B: delete audit logs older than 90 days | 210 GB | free | about 3 months | No: the logs are gone |
| C: move audit logs older than 90 days to S3, then delete them from the database | 210 GB | about $5 a month and 2 hours of work | about 3 months | Yes: the logs can be restored from S3 |

I pick C because it is cheap and it keeps the old logs. B and C only buy about 3 months, so we will need a log retention rule or more disk before March. If you choose C, I can start today and finish well before the disk fills.
