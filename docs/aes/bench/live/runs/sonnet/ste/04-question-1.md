**Decision needed: the staging database disk is almost full**

The staging database disk is 97% full (485 GB of 500 GB). It grows by about 2.5 GB each day. The disk will be full in about 6 days. When the disk is full, staging cannot write data.

**Options**

- **Option A: Make the disk bigger.** Increase the disk to 1 TB. This adds 500 GB of space. It costs $180 more each month. You cannot make the disk smaller again.
- **Option B: Delete old audit logs.** Delete the audit logs that are older than 90 days. This gives 210 GB of space. It costs nothing. You cannot undo this action.
- **Option C: Move old audit logs to S3.** Copy the audit logs that are older than 90 days to S3. Then delete them from the database. This gives 210 GB of space, which is about 3 months of growth. It costs about $5 each month and 2 hours of work. You can restore the logs from S3.

**Recommendation**

I recommend option C. It costs little, and it keeps the logs. Option B loses the logs for good. Option A costs the most, and you cannot reverse it. Option C gives you 3 months to plan a long-term fix.

Tell me which option you choose. I will not change anything until you answer.
