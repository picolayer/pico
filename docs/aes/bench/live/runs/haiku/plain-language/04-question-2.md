**Subject: Staging database disk will be full in about 6 days. I need you to choose a fix.**

The staging database disk is 97% full. It uses 485 GB of 500 GB and grows about 2.5 GB each day. At this rate, it fills up around December 13. When it is full, staging stops accepting writes.

You must choose one of three options:

| Option | What it does | Space freed | Cost | Can we undo it? |
|---|---|---|---|---|
| **A.** Grow the disk to 1 TB | Adds capacity | 500 GB | $180 more per month | No. The disk cannot shrink. |
| **B.** Delete audit logs older than 90 days | Removes old logs | 210 GB | Free | No. The logs are gone. |
| **C.** Move audit logs older than 90 days to Amazon S3 (Amazon Simple Storage Service), then delete them from the database | Archives old logs | 210 GB | About $5 per month and about 2 hours of my work | Yes. We can restore the logs from S3. |

**My recommendation: Option C.** It keeps the logs, costs little, and you can reverse it. Option A costs the most. Option B deletes the logs for good.

Option C gives us about 3 months of space. We will need a longer fix before then.

**What I need from you:** Reply with A, B, or C. I suggest you reply by December 10, so I have time to finish before the disk fills.
