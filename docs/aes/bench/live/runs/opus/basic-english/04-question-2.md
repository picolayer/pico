# Staging database disk will be full in about 6 days

The staging database disk is **97% full** (485 of 500 GB). It is getting bigger by about 2.5 GB a day, so it will be full in **about 6 days**. When it is full, staging will not let any new data be put in.

I have three ways for us to go. I need a decision from you before I do anything.

**A. Make the disk 1 TB**
- This gives 500 GB more space.
- The price is $180 more every month.
- There is no way to make the disk smaller again.

**B. Take out audit logs older than 90 days**
- This gives 210 GB of space, with no price.
- There is no way to get these logs back.

**C. Put audit logs older than 90 days in S3, then take them out of the database**
- This gives the same 210 GB, about 3 months of space at the present rate.
- The price is about $5 a month and 2 hours of work.
- If necessary, we are able to get the logs back from S3.

**My suggestion is C.** It gives us space at a low price, and we keep the logs. With C or B, this question will come up again in about 3 months.

Which one is your decision, A, B, or C? If you say C, I will do the work, and there will still be some days in hand before the disk is full.
