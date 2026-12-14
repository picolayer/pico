**Subject: Staging database disk will be full in about 6 days**

The staging database disk is 97% full: 485 GB of 500 GB is in use. It grows about 2.5 GB each day. When it is full, staging will no longer take new writes. So we need to make a choice soon. There are three ways to do it.

**Option A: Make the disk bigger, to 1 TB.** This gives us 500 GB more space. It costs $180 more each month. The disk cannot be made smaller again later.

**Option B: Delete the audit logs older than 90 days.** This gives us 210 GB. It costs nothing. But it cannot be undone, so the logs will be gone for good.

**Option C: Move the audit logs older than 90 days to S3, then delete them from the database.** This gives us 210 GB, about 3 months of growth. It costs about $5 a month and about 2 hours of work. The logs can be got back from S3 later if we need them.

I would say Option C is the best. It frees the space, costs little, and keeps the logs safe.

Please tell me which option you want. If you say C, I will go ahead. Until then, I will keep watching the disk.
