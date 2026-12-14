Four of five tables are migrated to pay-v2: charges, customers, invoices and payouts. Row counts match pay-old on all four, 18.2M rows in total, checked with scripts/verify_counts.sh.

The refunds table is blocked on a table lock. I think the nightly job recon-nightly holds that lock, and it runs until 02:00 UTC. Not verified: I have not confirmed the lock holder.

My plan is to retry the refunds migration at 02:15 UTC and expect it to finish by 03:00 UTC. Nothing needs you right now.
