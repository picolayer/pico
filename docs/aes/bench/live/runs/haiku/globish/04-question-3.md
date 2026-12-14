**Subject: Staging database disk is almost full**

I found a problem on staging. The database disk is almost full.

- Used: 485 gigabytes of 500 gigabytes (97%).
- Growth: about 2.5 gigabytes each day.
- Time left: about 6 days.
- When the disk is full, staging stops saving new data.

You need to choose one option.

**Option A: Increase the disk to 1 terabyte.**
- Adds 500 gigabytes of space.
- Costs $180 more each month.
- The disk cannot be made smaller again.

**Option B: Delete audit logs older than 90 days.**
- Adds 210 gigabytes of space.
- Costs nothing.
- Deleted logs cannot be recovered. This cannot be undone.

**Option C: Move audit logs older than 90 days to S3. Then delete them from the database.**
- Adds 210 gigabytes of space. This is about 3 months of growth.
- Costs about $5 each month.
- Takes about 2 hours of work.
- You can restore the logs from S3.

My recommendation is Option C. It keeps the logs and costs very little.

Which option do you want? Please reply with A, B, or C.
