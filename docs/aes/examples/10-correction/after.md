Correction: the payments migration is not finished. The refunds table on pay-v2 is missing 26,536 rows, so 4 of the 5 tables have moved, not 5 of 5.

`scripts/verify_counts.sh` found 2,104,880 rows in refunds on pay-v2 and 2,131,416 on pay-old. My guess, not verified: the missing rows came in during the copy.

The refunds service must stay on pay-old until the counts match. I will copy the missing rows again and run the check at 16:00 UTC.

When the check passes, should I switch the refunds service to pay-v2, or wait for you?
