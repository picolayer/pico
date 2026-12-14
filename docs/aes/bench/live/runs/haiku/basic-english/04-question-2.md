Hello. While I was watching the staging system, I found a problem. I need you to choose what we do.

The staging database disk is almost full. It has 485 GB of 500 GB in use. It grows about 2.5 GB each day, so it will be full in about 6 days. When it is full, staging will not take in new data.

You have three choices:

**A.** Make the disk bigger, up to 1 TB. This gives 500 GB more room. It costs $180 more each month. The disk cannot be made smaller again later.

**B.** Take out audit logs older than 90 days. This gives 210 GB of room. It costs nothing. The logs cannot be got back.

**C.** Move audit logs older than 90 days to S3, then take them out of the database. This gives 210 GB of room, about 3 months of growth. It costs about $5 a month and about 2 hours of work. The logs can be got back from S3.

My choice is C. It keeps the logs safe, costs little, and gives us room for about 3 months.

Which choice do you want? Please answer A, B, or C. I will wait for your answer before I do anything.
