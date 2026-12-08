# Staging database disk is 97% full: please choose a fix

**You need to decide within the next few days.** The staging database disk will be full in about 6 days. Once it's full, staging stops accepting writes.

## What I found

- The disk holds 485 of 500 GB (97%).
- It grows about 2.5 GB a day.

## Your options

| Option | What it does | Space freed | Cost | Can you undo it? |
|---|---|---|---|---|
| **A. Grow the disk** | Doubles the disk to 1 TB | 500 GB (about 7 months of growth) | $180 a month more | No. The disk can't shrink back. |
| **B. Delete old audit logs** | Deletes audit logs older than 90 days | 210 GB (about 3 months) | Free | No. The logs are gone for good. |
| **C. Archive old audit logs** | Moves audit logs older than 90 days to Amazon S3 storage, then deletes them from the database | 210 GB (about 3 months) | About $5 a month, plus 2 hours of my work | Yes. You can restore the logs from S3. |

## My recommendation: Option C

- It costs much less than growing the disk.
- It keeps the logs, so we lose nothing.
- It gives us about 3 months to plan a long-term fix.

Options B and C both buy about 3 months. After that, we will need to make this choice again.

## What I need from you

Reply with **A**, **B** or **C**. If you choose C, I'll start right away and finish in about 2 hours. That leaves plenty of time before the disk fills.
