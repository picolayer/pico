# AES changelog

Each change to a rule or a word list gets a line here and a new version.

## 0.3 - 2026-12-07

- New rule F15, link what you name. PRs, issues, commits, CI runs, files, docs, dashboards and threads are links the first time the text names them. Vale rule `AES.BareRefs` (warning) flags a PR, issue or commit named by its number alone. It leaves GitHub closing keywords such as `Closes #198` alone. `AES.UnlinkedNames` (suggestion) flags CI runs, dashboards, threads and docs named without a link.
- New rule F16, the result first: when the work made something the reader must open, it goes first, on its own line, as `PR: <link>` or `Issue: <link>`. Related links and background go in a later paragraph. In a report between agents, the `Result` field starts with the link. Vale rule `AES.ResultFirst` (suggestion) flags a message that names 2 or more PRs or issues without a result line at the top.
- The benchmark has a `result` penalty (up to 10 points) for pairs whose dataset entry marks a result, a `links` metric, and a `--result` option. A result line at the top does not count towards `words_to_answer` (F1).
- F1, F12, A2 and A4 now point to the new rules. The prompt block has a line for each.
- The examples link their PRs, issues and commits. 02 and 06 put the PR first. A new pair, 09-work-report, shows a message that names 5 PRs and an issue.
- Source for these changes: Pico user feedback. Agent reports named several PRs without links, and readers could not tell which one was new.

## 0.2 - 2026-12-07

- New rule S8, say something: cut a sentence that says nothing in plain words. Vale rule `AES.EmptyClaims` (suggestion) flags common claims without content.
- W1 now says that a hard topic does not call for hard words, for readers who know the topic better than they know English.
- `AES.PlainWords` has 12 more swaps, such as `accomplished` to `do` and `regarding` to `about`.
- The prompt block has both changes. The live test still shows results for the 0.1 block.
- Source for these changes: Paul Graham's 2021 essay on plain writing, at https://paulgraham.com/simply.html.

## 0.1 - 2026-12-07

- First draft: 43 rules for words (W1 to W13), sentences (S1 to S7), format (F1 to F14) and messages between agents (A1 to A9).
- The AES Vale style: 22 rules for all text and 2 for messages between agents.
- The AES prompt block, 8 example pairs, the benchmark and the live test.
- The stock AI word list follows the Wikipedia list as of 2026-10 and Kobak and others (2024).
