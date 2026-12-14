Hello. I am watching the staging system, and I need you to choose what we do next.

The staging database disk is close to full. It has 485 GB of 500 GB used (97%). It grows about 2.5 GB each day, so it will be full in about 6 days. When it is full, staging will stop saving new data.

There are three ways to make more space:

**A. Make the disk bigger, to 1 TB.** This gives 500 GB more space. It costs $180 more each month. A disk cannot be made smaller again after this.

**B. Take away audit logs older than 90 days.** This gives 210 GB of space. It costs nothing. It cannot be put back once it is done.

**C. Send audit logs older than 90 days to S3, then take them out of the database.** This gives 210 GB of space, about 3 months of growth. It costs about $5 each month and about 2 hours of work. The logs can be got back from S3 later.

I would choose C. It keeps the logs, it costs very little, and it gives us about 3 months of room.

Please say A, B, or C. I suggest we decide in the next few days, before the disk is full.
