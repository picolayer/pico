# AES examples

Each folder holds one message written two ways, with the same facts in both. `before.md` is how agents often write by default. `after.md` is the AES rewrite. Open both on GitHub to see the formatting as a reader sees it.

I wrote the `before` versions by hand. Each one shows faults that [research.md](../research.md) documents, at about the density that model output shows them. They are not samples from one model. For real model output, see the live A/B in [bench/live](../bench/live).

| Example | Situation | Rules the rewrite applies |
|---|---|---|
| [01-status-update](01-status-update) | The user asks where a database migration stands. | F1 answer first, F6 no headings, F10 no emoji, W6 one hedge with its reason, F11 no recap |
| [02-error-report](02-error-report) | The agent found and fixed a login bug, and needs a review and a decision. | F16 the PR first, F1, S1 short sentences, S5 proof not hopes, F13 one clear question, F15 links |
| [03-pr-summary](03-pr-summary) | A pull request description. | W8 no stock AI words, F5 a short list for parallel items, F6, F14 what is not in the pull request |
| [04-question](04-question) | The agent needs the user to choose how to free disk space. | F13 question first, F8 a table to compare options, W5 no sign-off |
| [05-a2a-brief](05-a2a-brief) | A lead agent hands a flaky test to a worker agent. | A3 the six brief fields, A2 absolute references, W6 the guess marked as a guess |
| [06-a2a-report](06-a2a-report) | The worker reports back and has broken a constraint. | A4 the six report fields, the broken constraint in the `Status` line, F16 the `Result` field starts with the PR, F14 |
| [07-howto](07-howto) | The user asks how to rotate a token. | S4 steps start with the verb, F5 a numbered list, F9 code blocks, the warning before the steps |
| [08-explanation](08-explanation) | The user asks why a build is slow. | F1, F5 prose instead of headings and bullets, F8 no table for two items, W6 |
| [09-work-report](09-work-report) | The agent upgraded a library and opened a PR. The message names 5 PRs and an issue. | F16 the new PR first, with related PRs in a later paragraph, F15 every PR, issue and CI run as a link |
| [10-correction](10-correction) | The agent told the user a migration was done, then found 26,536 rows missing. | A10 `Correction:` first, W14 no idioms, W15 verbs not nouns, S9 a positive question, S10 the failure named, W16 `must` |

[bench/dataset.toml](../bench/dataset.toml) lists the pairs for the benchmark. For each pair it holds a pattern for the bottom line and patterns for the facts that both versions must keep. For pairs where the work made a PR, it also holds a pattern for that PR's link.
