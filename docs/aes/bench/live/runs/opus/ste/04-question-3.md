# Decision needed: the staging database disk is almost full

The staging database disk is at 97% (485 GB of 500 GB). The data increases by approximately 2.5 GB each day. At this rate, the disk will be full in approximately 6 days. When the disk is full, staging will stop all writes.

## Options

| Option | Action | Space made available | Cost | Can you undo it? |
|---|---|---|---|---|
| A | Increase the disk size to 1 TB. | 500 GB | $180 more each month | No. You cannot make the disk smaller again. |
| B | Delete the audit logs that are older than 90 days. | 210 GB | $0 | No. The logs are deleted permanently. |
| C | Move the audit logs that are older than 90 days to S3. Then delete them from the database. | 210 GB (approximately 3 months of growth) | Approximately $5 each month, and 2 hours of work | Yes. You can restore the logs from S3. |

## Recommendation

I recommend Option C. It makes the same space available as Option B, and it keeps a copy of the logs. The cost is low. Option A costs more each month, and you cannot reverse it.

Option C gives us approximately 3 months. Before that time ends, we must make a decision for the long term.

## Action

Tell me which option to use. The disk will be full in approximately 6 days. Thus, I must have your decision soon.
