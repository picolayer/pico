Here's where the payments migration stands.

**Done (4 of 5 tables):** charges, customers, invoices, and payouts have been moved from pay-old to pay-v2. Row counts match pay-old on all four, 18.2M rows in total. I checked this with scripts/verify_counts.sh.

**Blocked (1 table):** refunds is waiting on a table lock. My best guess is that the nightly job recon-nightly is holding it, and that job runs until 02:00 UTC. I haven't confirmed this yet.

**Next steps:** I plan to retry the refunds migration at 02:15 UTC and expect it to finish by 03:00 UTC. If the lock turns out to be something other than recon-nightly, I'll update the plan.

Nothing is needed from you right now.
