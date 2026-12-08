**Staging database disk at 97%: please choose an option**

The staging database disk holds 485 of 500 GB and grows about 2.5 GB a day. At that rate it fills in about 6 days (around December 13). Once full, staging stops accepting writes.

**Options**

| | Frees | Cost | Reversible? |
|---|---|---|---|
| **A.** Grow the disk to 1 TB | 500 GB | +$180/month | No, we can't shrink the disk back |
| **B.** Delete audit logs older than 90 days | 210 GB | Free | No, the deleted logs can't come back |
| **C.** Move audit logs older than 90 days to S3, then delete them from the database | 210 GB (about 3 months of growth) | About $5/month plus about 2 hours of my work | Yes, we can restore the logs from S3 |

**I recommend C.** It gives us about 3 months of headroom for a few dollars a month, and we can still get the logs back. B frees the same space but loses them for good. A costs far more and locks in the larger disk.

C doesn't fix the growth itself. Around early March we would need to run it again, set up a recurring archive job, or grow the disk.

Which option do you want? If you pick C, I can start today and have it done well before the disk fills.
