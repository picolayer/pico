The staging database disk will be full in about 6 days. How should I free space?

It is at 97% (485 of 500 GB) and grows about 2.5 GB a day. When it is full, staging stops accepting writes.

| Option | Frees | Cost | Undo |
|---|---|---|---|
| A. Grow the disk to 1 TB | 500 GB | $180 a month | The disk cannot shrink back |
| B. Delete audit logs older than 90 days | 210 GB | Nothing | Cannot undo |
| C. Move audit logs older than 90 days to S3, then delete them | 210 GB | $5 a month, 2 hours of work | Restore from S3 |

I recommend C: it buys about 3 months at the current growth and keeps the logs.
