Four of five tables have migrated to pay-v2: charges, customers, invoices, and payouts. Row counts match pay-old on all four, totaling 18.2M rows. I checked the counts with `scripts/verify_counts.sh`.

The refunds migration stopped while it waited for a table lock. I think the nightly job `recon-nightly` holds the lock. That job runs until 02:00 UTC. I have not confirmed this yet.

I plan to retry the refunds migration at 02:15 UTC and expect to finish by 03:00 UTC. I need nothing from you.
