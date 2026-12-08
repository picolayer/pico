Hey! Quick heads-up: I jumped the gun a bit earlier on the payments migration. 😅

It turns out there was a small hiccup with the refunds table. After performing a review of the row counts with verify_counts, it looks like not all rows made it over to pay-v2. pay-v2 has 2,104,880 rows and pay-old has 2,131,416, so the discrepancy of 26,536 rows is not insignificant. My best guess is that these rows were written during the copy, but I'm still in the weeds on that.

**Shouldn't we hold off on switching the refunds service to pay-v2 until this is ironed out?** It is recommended that the switch shall wait until the counts match. I'll re-copy the missing rows and circle back around 16:00 UTC once I've had a chance to make a determination on the root cause.

Let me know what you think!
