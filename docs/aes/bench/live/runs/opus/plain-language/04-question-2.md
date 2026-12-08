# Staging database disk is nearly full: I need you to choose a fix

The staging database disk will be full in about 6 days, around **December 13**. When it fills, staging stops accepting writes. I need your choice of one option below.

**I recommend Option C.** It frees the space for about $5 a month, and we can get the logs back if we need them.

## Where things stand

- The disk is 97% full: 485 of 500 GB used.
- It grows about 2.5 GB a day.

## Your options

| | A: Grow the disk to 1 TB | B: Delete old audit logs | C: Move old audit logs to S3, then delete them from the database |
|---|---|---|---|
| **Space freed** | 500 GB | 210 GB | 210 GB |
| **Time this buys** | About 7 months | About 3 months | About 3 months |
| **Cost** | $180 more a month | Free | About $5 a month |
| **Work** | Small | Small | About 2 hours |
| **Can we undo it?** | No. The disk cannot shrink back. | No. The logs are gone for good. | Yes. We can restore the logs from S3. |

"Old audit logs" means audit logs older than 90 days. S3 is Amazon's file storage service.

## Why I recommend C

- It costs much less than A.
- Unlike B, it keeps the logs, so we can restore them if we need them.
- The 2 hours of work fits well within the 6 days we have.

C frees about 3 months of growth. It does not fix the growth itself, so we will need to look at this again in about 3 months.

## What I need from you

Reply with A, B or C. If you choose C, I can start today.
