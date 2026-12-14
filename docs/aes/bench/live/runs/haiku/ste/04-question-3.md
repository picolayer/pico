**Staging database disk: decision needed**

The disk of the staging database is 97% full. It uses 485 of 500 GB. The disk grows about 2.5 GB each day. At this rate, the disk is full in about 6 days. When the disk is full, staging does not accept writes.

You must choose one option.

**Option A: Increase the disk to 1 TB.**
This adds 500 GB. It costs $180 more each month. You cannot reduce the disk later.

**Option B: Delete the audit logs that are older than 90 days.**
Do not choose option B if you must keep these logs. Deleted logs cannot be restored.
This adds 210 GB. It has no cost.

**Option C: Move the audit logs that are older than 90 days to Amazon S3, then delete them from the database.**
Check the copy in S3 before you delete the logs from the database.
This adds 210 GB, which is about 3 months of growth. It costs about $5 each month and needs about 2 hours of work. You can restore the logs from S3.

I recommend option C. It adds the same space as option B, and it keeps the logs. It costs little. Option A costs more each month, and you cannot reverse it.

Reply with A, B, or C. Please reply soon. The disk is full in about 6 days.
