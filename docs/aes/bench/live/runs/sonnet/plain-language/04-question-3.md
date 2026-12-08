**Decision needed: the staging database disk is almost full**

The staging database disk is at 97% (485 of 500 GB). It grows about 2.5 GB a day, so it will be full in about 6 days. When it is full, staging stops accepting writes.

I recommend option C. Please tell me which option you want.

| Option | What it does | Space freed | Cost | Can you undo it? |
|---|---|---|---|---|
| A | Grow the disk to 1 TB | 500 GB | $180 more a month | No. The disk cannot be shrunk back. |
| B | Delete audit logs older than 90 days | 210 GB | Free | No. The logs are gone for good. |
| C | Move audit logs older than 90 days to S3, then delete them from the database | 210 GB | About $5 a month, plus 2 hours of work | Yes. You can restore the logs from S3. |

**Why I pick C**

- It frees about 3 months of growth, so it gives you time.
- It costs far less than A.
- It keeps the logs, which B does not.

**What C does not do**

C does not fix the growth. At 2.5 GB a day, the disk fills again in about 3 months. If you want a lasting fix, you could do C now and plan A or a cleanup rule later.

Reply with A, B, or C, and I will start.
