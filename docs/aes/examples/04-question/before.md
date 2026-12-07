I wanted to give you a heads-up about something I noticed while monitoring the staging environment. The staging database is currently at around 97% disk usage (approximately 485 GB out of 500 GB), and based on the current growth rate of roughly 2.5 GB per day, it looks like it could potentially fill up in about 6 days.

There are a few different ways we could approach this, and each has its own pros and cons:

**Option 1: Increase the disk size.** We could resize the disk to 1 TB. This would give us plenty of headroom, but it would increase costs by about $180 a month. It's also worth noting that disks can't be shrunk back once they've been grown.

**Option 2: Clean up old data.** Another approach would be to delete audit logs older than 90 days. This would free up about 210 GB, which is significant. However, this is irreversible, so we'd want to be careful.

**Option 3: Archive to S3.** Alternatively, we could move the audit logs older than 90 days to S3 and then delete them from the database. This would also free up about 210 GB and would only cost about $5 a month, though it would take around 2 hours of work to set up. The advantage here is that we could restore the logs from S3 if we ever needed them.

There are also some other things we could consider, such as compressing tables or adjusting retention policies more broadly, but those would require more investigation.

If the disk fills up, staging will stop accepting writes, so we should probably decide on something soon. What would you like me to do? Let me know how you'd like to proceed!
