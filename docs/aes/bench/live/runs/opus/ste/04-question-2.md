# Staging database disk: decide before 13 December

The staging database disk is 97% full (485 of 500 GB). The disk usage increases by approximately 2.5 GB each day. Thus, the disk will be full in approximately 6 days, on or near 13 December. When the disk is full, staging will not accept writes.

## Options

| Option | Space you get | Cost | Can you go back? |
|---|---|---|---|
| A: Increase the disk to 1 TB | 500 GB | $180 more each month | No. You cannot make the disk smaller again. |
| B: Delete the audit logs older than 90 days | 210 GB | $0 | No. You cannot get the deleted logs back. |
| C: Move the audit logs older than 90 days to S3, then delete them from the database | 210 GB | Approximately $5 each month and 2 hours of work | Yes. You can restore the logs from S3. |

Options B and C give approximately 3 months of space at the current rate of increase.

## My recommendation

I recommend Option C. It has a low cost, and you keep a copy of the logs. After approximately 3 months, the disk will be full again. Then we must do this task again or choose a different option.

## Decision

Tell me which option to use: A, B, or C.

CAUTION: Do not choose Option B if a person or a rule possibly needs the old audit logs. When I delete these logs, you cannot get them back.

I will not make changes until you tell me your decision.
