**Staging database disk is at 97% and will be full in about 6 days. I need you to pick a fix.**

It's using 485 of 500 GB and growing about 2.5 GB a day. When it fills, staging stops accepting writes.

**Options**

- **A: Grow the disk to 1 TB.** Frees 500 GB and costs $180 a month more. The disk can't be shrunk back afterward.
- **B: Delete audit logs older than 90 days.** Frees 210 GB at no cost, but it can't be undone.
- **C: Archive audit logs older than 90 days to S3, then delete them from the database.** Frees 210 GB, which is about 3 months of growth. It costs about $5 a month and about 2 hours of work. Logs can be restored from S3 later.

**My recommendation: C.** It buys about 3 months, costs little, and keeps the logs recoverable. B gives the same space but is irreversible. A is the most expensive and permanent, and only postpones the problem.

C doesn't solve the growth itself, so we'd still want a retention policy or a bigger fix within those 3 months. You could also do C now and A later if needed.

Which option should I go with? I haven't changed anything yet.
