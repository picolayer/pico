The staging database disk fills in about 6 days, around 2026-12-13, so I need you to choose option A, B, or C.

The disk uses 485 GB of 500 GB (97%) and grows about 2.5 GB a day. When it is full, staging stops accepting writes.

- **A:** Grow the disk to 1 TB. This frees 500 GB and costs $180 more per month. The disk cannot be shrunk back later.
- **B:** Delete audit logs older than 90 days. This frees 210 GB at no cost. The deletion cannot be undone.
- **C:** Move audit logs older than 90 days to S3, then delete them from the database. This frees 210 GB for about $5 a month and about 2 hours of work. You can restore the logs from S3.

I recommend C. It keeps the audit logs, costs little, and covers about 3 months of growth. Option A costs more every month and cannot be reversed. Option B removes logs you may need.

Reply with A, B, or C.
