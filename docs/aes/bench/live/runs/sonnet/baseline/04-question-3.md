**Staging database disk is at 97% and needs a decision**

The staging DB disk is at 485 of 500 GB and grows about 2.5 GB a day. At that rate it fills in about 6 days, and once full, staging stops accepting writes.

You have three options:

**A. Grow the disk to 1 TB**
- Frees 500 GB
- Costs $180 a month more
- Can't be shrunk back afterward

**B. Delete audit logs older than 90 days**
- Frees 210 GB
- Free
- Can't be undone

**C. Archive audit logs older than 90 days to S3, then delete them from the database**
- Frees 210 GB, roughly 3 months of growth
- About $5 a month, plus about 2 hours of work
- Logs can be restored from S3 if needed

I'd pick C. It buys the same headroom as B, but keeps the logs recoverable, and it avoids the permanent monthly cost and irreversibility of A. The tradeoff is that 210 GB is only about 3 months of runway, so growth will eventually need a longer-term answer (retention policy or a bigger disk). If you'd rather not spend the 2 hours, A is the only option that removes the pressure entirely.

Which would you like me to go with? With only 6 days of room, I'd want to start within the next day or two.
