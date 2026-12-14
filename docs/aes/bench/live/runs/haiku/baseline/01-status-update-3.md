Here's where the payments migration stands.

**Done (4 of 5 tables):** charges, customers, invoices, and payouts have all been moved from pay-old to pay-v2. Row counts match pay-old on all four, 18.2M rows total. I checked this with scripts/verify_counts.sh.

**Blocked (1 table):** refunds is waiting on a table lock. My best guess is that the nightly job recon-nightly is holding it, and that job runs until 02:00 UTC. I haven't confirmed that yet, so treat it as a likely cause, not a verified one.

**Next steps:** I plan to retry the refunds migration at 02:15 UTC, after the nightly job should be finished. If it goes as expected, I expect the whole migration to be complete by 03:00 UTC.

Nothing needs your input right now. I'll let you know if the retry fails or if the lock turns out to be from something other than recon-nightly.
