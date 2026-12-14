Hi, I was checking staging and found a disk problem that needs a decision from you.

**The staging database disk is 97% full** (485 of 500 GB) and growing about 2.5 GB a day. At that rate it will be full in about 6 days. When it fills, staging stops accepting writes.

You have three options:

**A. Grow the disk to 1 TB**
- Frees 500 GB, so this is the most headroom.
- Costs about $180 more per month.
- Cannot be undone. The disk can't be shrunk back later.

**B. Delete audit logs older than 90 days**
- Frees 210 GB at no cost.
- Cannot be undone. The logs are gone.

**C. Move audit logs older than 90 days to S3, then delete them from the database**
- Frees 210 GB, about 3 months of growth.
- Costs about $5 a month and takes about 2 hours of work.
- The logs can be restored from S3 if needed.

I'd recommend **C**. It frees the same space as B without losing the audit data, and it costs far less than A. Option A also leaves us paying for capacity we may not need.

Which option do you want? If you choose C, I can start on it. Before I delete anything from the database, I'll confirm the S3 copies are complete and readable. Please also tell me if audit logs have retention requirements I should know about, since that affects whether deleting them is acceptable under B or C.
