# Staging database disk will be full in about 6 days

The staging database disk is 97% full (485 of 500 GB). It grows about 2.5 GB each day. It will be full around December 13, 2026. When it is full, staging stops accepting writes.

You must choose one option before then.

## Your options

| | A: Grow the disk | B: Delete old logs | C: Archive old logs to S3 |
|---|---|---|---|
| Space freed | 500 GB | 210 GB (about 3 months) | 210 GB (about 3 months) |
| Monthly cost | $180 more | Free | About $5 |
| Work needed | Little | Little | About 2 hours |
| Can it be undone? | No. The disk cannot shrink. | No. Logs are gone. | Yes. Logs can be restored from S3. |

S3 is Amazon Simple Storage Service, a low-cost file storage service.

## My recommendation

I recommend **Option C**. It frees the same space as Option B. It keeps the logs, so you can restore them later. It costs about $5 a month, far less than Option A.

## What I need from you

Reply with **A, B, or C**.

If you choose C, I will start the archive work now.
