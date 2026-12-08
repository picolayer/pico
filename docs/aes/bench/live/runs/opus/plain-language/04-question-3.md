# The staging database disk fills in about 6 days. Please choose a fix.

The disk is 97% full (485 of 500 GB) and grows about 2.5 GB a day. When it fills, staging stops accepting writes. I need your choice in the next few days so I have time to do the work.

## Your options

| Option | What it does | Space freed | Cost | Can you undo it? |
|---|---|---|---|---|
| **A. Grow the disk** | Increase the disk to 1 TB | 500 GB | $180 more a month | No. You cannot shrink the disk later. |
| **B. Delete old audit logs** | Delete audit logs older than 90 days | 210 GB | Free | No. The logs are gone. |
| **C. Archive old audit logs** | Copy audit logs older than 90 days to Amazon S3 storage, then delete them from the database | 210 GB | About $5 a month and 2 hours of my work | Yes. You can restore the logs from S3. |

## My recommendation: Option C

- It costs little.
- It keeps the logs, so you lose nothing.
- It avoids a permanent $180 monthly cost.

Options B and C free about 3 months of growth. After that, the disk fills again unless we archive logs on a schedule or grow the disk then.

## What I need from you

Reply with A, B, or C. If you choose C, I start the work right away.
