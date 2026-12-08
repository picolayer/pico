The staging database disk is nearly full: 97% (485 of 500 GB). It goes up by about 2.5 GB a day, so it will be full in about 6 days. At that point staging will not take any more writes.

I see three ways out. I need you to say which one to take.

**A. Make the disk 1 TB**
- Gives 500 GB more room.
- The price is $180 more a month.
- The disk may not be made smaller again.

**B. Delete audit logs older than 90 days**
- Gives back 210 GB.
- There is no cost.
- There is no way back. The logs will be gone for good.

**C. Put audit logs older than 90 days in S3, then take them out of the database**
- Gives back 210 GB, about 3 months of room.
- The price is about $5 a month and about 2 hours of work.
- The logs may be got back from S3 at any time.

I would take C. It gives the same room as B, but we do not lose the logs. A gives the most room, but it costs the most and cannot be turned back. C will keep us going for about 3 months, and then we will have the same trouble again. A longer answer may be needed by then.

Which one do you say? If it is C, I will get it going now.
