Hi! I need your help with something. So there's this flaky test in the payments repo that's been causing problems for a while now. It's the refund webhook retries one. It fails on CI sometimes, maybe like 1 in 5 runs, and it's getting pretty annoying for the team. I think it started around yesterday or the day before.

The error is something like "expected 3 calls, got 2". I think it might have something to do with timing, since the test uses time.sleep, but I'm not 100% sure. Could you look into it and fix it? Oh, and please don't touch the retry logic itself since someone else is working on that in another PR. Also don't just skip the test, we want it actually fixed.

Make sure everything is good before you're done and let me know how it goes! Thanks so much! 🙏
