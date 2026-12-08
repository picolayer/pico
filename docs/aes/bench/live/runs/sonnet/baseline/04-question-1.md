**Staging database disk is at 97% and needs a decision.** It's at 485 of 500 GB and growing about 2.5 GB a day, so it will be full in roughly 6 days. When it fills, staging stops accepting writes.

Options:

- **A. Grow the disk to 1 TB.** Frees 500 GB and costs $180 a month more. The disk can't be shrunk back afterward.
- **B. Delete audit logs older than 90 days.** Frees 210 GB at no cost, but it can't be undone.
- **C. Archive audit logs older than 90 days to S3, then delete them from the database.** Frees 210 GB, about 3 months of growth. Costs about $5 a month and 2 hours of work. Logs can be restored from S3 if needed.

**I recommend C.** It buys the same headroom as B without losing the logs, and it avoids the permanent $180 a month and irreversible resize of A. The tradeoff is that 210 GB only buys about 3 months, so if growth continues you'll need a longer-term fix (retention policy or a larger disk) before then.

Which option do you want? If you pick C, I'll start with the S3 export and verify it before deleting anything from the database.
