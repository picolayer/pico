**Decision needed: the staging database disk is almost full**

The staging database disk is at 97% (485 of 500 GB). It grows about 2.5 GB a day, so it will be full in about 6 days. When it is full, staging stops accepting writes.

Please choose one of these options:

| | Option | Space freed | Cost | Can you undo it? |
|---|---|---|---|---|
| A | Grow the disk to 1 TB | 500 GB | $180 more a month | No. The disk cannot be shrunk back. |
| B | Delete audit logs older than 90 days | 210 GB | Free | No. The logs are gone for good. |
| C | Move audit logs older than 90 days to S3, then delete them from the database | 210 GB | About $5 a month, plus 2 hours of work | Yes. We can restore the logs from S3. |

Options B and C free about 3 months of growth. After that, the disk fills again. Option A gives much more room, but it adds a permanent monthly cost.

**My recommendation: Option C.** It costs little, and it keeps the logs. If we need them later, we can restore them. It also gives us about 3 months to decide on a longer-term fix.

Reply with A, B, or C, and I will start. Because the disk fills in about 6 days, please answer within the next few days.
