Which option do you want for the staging database disk: A, B or C? I recommend C.

The disk is at 97%, with 485 of 500 GB used. It grows about 2.5 GB a day, so it will be full in about 6 days, around 2026-12-13. When it is full, staging stops accepting writes.

| Option | Space freed | Cost | Work | Can be undone |
|---|---|---|---|---|
| A: grow the disk to 1 TB | 500 GB | $180 a month more | none listed | No, the disk cannot be shrunk back |
| B: delete audit logs older than 90 days | 210 GB | free | none listed | No, the logs are gone |
| C: move audit logs older than 90 days to S3, then delete them from the database | 210 GB | about $5 a month | about 2 hours | Yes, logs can be restored from S3 |

I pick C because it frees the same space as B and keeps the logs. It costs much less than A. The 210 GB from B or C covers about 3 months of growth, so the disk will need attention again around March 2027.
