# AES changelog

Each change to a rule or a word list gets a line here and a new version.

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
