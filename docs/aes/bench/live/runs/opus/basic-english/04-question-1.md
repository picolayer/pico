# Staging database disk is nearly full

**Now:** 485 of 500 GB (97%) is in use. It goes up about 2.5 GB every day. **In about 6 days** it will be full, and then staging will not take any new data.

**Three plans:**

| Plan | What I do | Space it gives | Price | Is there a way back? |
|---|---|---|---|---|
| **A** | Make the disk bigger, to 1 TB | 500 GB | $180 more every month | No. The disk may not be made smaller again. |
| **B** | Take out audit logs older than 90 days | 210 GB | Nothing | No. The logs are gone. |
| **C** | Send audit logs older than 90 days to S3, then take them out of the database | 210 GB (about 3 months of growth) | About $5 a month and 2 hours of work | Yes. We may get the logs back from S3. |

**I would take C.** The price is low, and we keep the logs.

**Which plan do you say?** I will do nothing till I have your answer.
