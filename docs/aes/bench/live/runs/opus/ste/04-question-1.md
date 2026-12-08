# Staging database disk: I need your decision in 6 days or fewer

The staging database disk is at 97% (485 GB of 500 GB). The data increases by approximately 2.5 GB each day. The disk will be full in approximately 6 days. When the disk is full, staging will not accept writes.

## Options

| Option | Action | Space it frees | Cost | Can you undo it? |
|---|---|---|---|---|
| A | Increase the disk size to 1 TB. | 500 GB | $180 more each month | No. You cannot decrease the disk size later. |
| B | Delete the audit logs that are older than 90 days. | 210 GB | $0 | No. The logs are gone permanently. |
| C | Move the audit logs that are older than 90 days to S3. Then delete them from the database. | 210 GB | Approximately $5 each month and 2 hours of work | Yes. You can restore the logs from S3. |

**CAUTION: Do not select Option B if you possibly need the old audit logs. You cannot get the logs back after the deletion.**

## My choice: Option C

Option C frees the same space as Option B, and you keep the logs. It costs much less than Option A.

Option C does not solve the problem permanently. The 210 GB is equal to approximately 3 months of growth. After that time, we must make a different decision.

## What I need from you

Reply with A, B, or C. I will start the work when you reply.
