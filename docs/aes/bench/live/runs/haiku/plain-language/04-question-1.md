**Staging database disk needs a decision within 6 days.** It is 97% full (485 of 500 GB) and grows about 2.5 GB a day. When it fills, staging stops accepting writes.

Choose one option:

| Option | What it does | Space freed | Cost | Can undo? |
|---|---|---|---|---|
| **A. Grow the disk** to 1 TB | Adds capacity | 500 GB | +$180 per month | No. The disk cannot shrink back. |
| **B. Delete old audit logs** (older than 90 days) | Removes logs from the database | 210 GB | Free | No |
| **C. Move old audit logs to Amazon S3, then delete them from the database** | Archives logs in cloud storage, then removes them from the database | 210 GB (about 3 months of growth) | About $5 per month, plus about 2 hours of my work | Yes. You can restore the logs from S3. |

**I recommend Option C.** It frees the same space as Option B, keeps the logs, and costs little. Option A costs the most and cannot be reversed.

Reply with A, B, or C. If you choose C, I will start right away. I need to finish it well before the disk fills.
