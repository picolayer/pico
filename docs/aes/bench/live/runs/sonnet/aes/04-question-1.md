Pick one of three ways to free space on the staging database disk; I recommend option C, which moves old audit logs to S3 and then deletes them from the database.

The disk is at 97% (485 of 500 GB) and grows about 2.5 GB a day. It will be full in about 6 days, around 2026-12-13, and staging will then stop accepting writes.

| Option | Action | Space freed | Cost | Reversible |
|---|---|---|---|---|
| A | Grow the disk to 1 TB | 500 GB | $180 a month more | No, the disk cannot be shrunk back |
| B | Delete audit logs older than 90 days | 210 GB | Free | No, the logs are gone |
| C | Move audit logs older than 90 days to S3, then delete them from the database | 210 GB | About $5 a month, plus 2 hours of work | Yes, restore from S3 |

I recommend C because it keeps the logs and costs little. It frees about 3 months of growth, so the disk will fill again after that and we will need a longer-term fix.

Should I start option C now?
