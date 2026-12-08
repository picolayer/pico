# AES: Agentic English Subset

AES is a standard for the English that agents write, for people and for other agents. It has 46 rules. A Vale style checks 25 of them, a benchmark checks 8 more, and review covers the other 13. A prompt block teaches the rules to an agent.

- [spec.md](spec.md): the rules, each with its reason, its source and its check.
- [prompt.md](prompt.md): the rules in about 430 words, to paste into an agent's system prompt.
- [research.md](research.md): controlled languages, complaints about model output, prose linters, and standards for messages between agents. Working notes are in [notes/](notes).
- [examples/](examples): 9 messages, each written the default way and the AES way.
- [vale/](vale) and [.vale.ini](.vale.ini): the AES linter.
- [bench/](bench): the benchmark, its dataset, and a live test against a model.

## Results

On the 9 hand-written pairs in [examples/](examples), the AES version scores higher in all 9. The mean score goes from 41.1 to 98.0, and both versions keep all 88 facts. Full output: [bench/results.md](bench/results.md).

In the live test, Claude Opus 5.5 wrote each of the 8 messages 3 times from the same notes. Once it had a plain system prompt, and once it also had the AES 0.1 prompt. The AES version scores higher in all 24 pairs. The mean score goes from 76.2 to 96.3. Full output: [bench/live/results.md](bench/live/results.md).

The live test ran before AES 0.3 added F15 and F16. Its notes give no links, so it does not test those two rules.

| Metric, mean per message | Examples before | Examples after | Live, plain prompt | Live, AES prompt |
|---|---|---|---|---|
| Score (0 to 100) | 41.1 | 98.0 | 76.2 | 96.3 |
| Words | 216 | 92 | 129 | 128 |
| Words before the bottom line | 111 | 8 | 27 | 10 |
| AES errors and warnings | 14.2 | 0 | 1.2 | 0.3 |
| Markup per 100 words | 5.9 | 2.6 | 10.5 | 2.1 |
| Bold | 2.9 | 0 | 5.5 | 0.2 |
| Emoji | 2.3 | 0 | 0.6 | 0 |
| Headings | 2.8 | 0 | 0.6 | 0 |
| Links | 0 | 1.8 | not measured | not measured |
| Result link first, of the 3 with a result | 0 | 3 | not measured | not measured |
| Flesch-Kincaid grade | 7.1 | 3.3 | 3.5 | 3.8 |
| proselint alerts | 0.9 | 0 | 0.1 | 0 |
| Facts kept | 88 of 88 | 88 of 88 | 226 of 228 | 227 of 228 |

The live test shows what a current model still gets wrong. Without the AES prompt, Opus 5.5 rarely pads or flatters. It still formats heavily, puts the answer after 27 words on average, ends with offers, and uses emoji in 14 places. With the prompt, those faults mostly go. The AES messages are not shorter. Their sentences are longer, because they replace bullet fragments with full sentences. So the readability formulas do not favour them.

## Run it

You need [Vale](https://vale.sh) and [uv](https://docs.astral.sh/uv/). The benchmark also runs proselint through `uvx` when it can.

```sh
brew install vale uv
```

Lint a file with the AES style, from the repo root:

```sh
vale --config docs/aes/.vale.ini path/to/reply.md
```

Vale exits with an error code only for errors. Add `--minAlertLevel=warning` to hide suggestions.

Score the example pairs:

```sh
uv run docs/aes/bench/aes_bench.py
```

Score any markdown file. `--kind` sets the length budget, and `--answer` is a pattern for the bottom line. `--result` is a pattern for the link to what the work made:

```sh
uv run docs/aes/bench/aes_bench.py reply.md --kind status --answer "4 of 5"
uv run docs/aes/bench/aes_bench.py report.md --kind status --result "pull/241"
```

Run the live test again. It needs the `claude` command, logged in, and makes 48 short model calls:

```sh
python3 docs/aes/bench/live/generate.py --samples 3 --model opus
uv run docs/aes/bench/aes_bench.py --dataset docs/aes/bench/live/live.toml
```

Add `--json out.json` to any benchmark run to get every metric and penalty.

## How the score works

The score is 100 minus six penalties. Two more apply to some messages: missing fields in briefs and reports, and a buried result when the dataset marks one. Each penalty has a cap, so no single fault can sink a score alone.

| Penalty | Cap | What it measures | Rules |
|---|---|---|---|
| lint | 25 | AES Vale alerts: 3 points for an error, 1.5 for a warning, 0.5 for a suggestion | W, S, F, A |
| format | 20 | Markup per 100 words above 8; headings in text under 300 words; extra bold; emoji; nested lists | F5 to F10 |
| readability | 15 | 2.5 points for each Flesch-Kincaid grade above 8 | S1 |
| sentences | 15 | Mean sentence length above 15 words; each sentence over 25 words | S1 |
| answer | 15 | A quarter point for each word before the bottom line | F1, F13 |
| length | 10 | Words over the budget for the kind of message | F3 |
| fields | 15 | Missing fields in a brief or a report, for messages between agents | A3, A4 |
| result | 10 | 5 points when the link to what the work made is not the first link at the top. 10 when the message has no link to it | F16 |

The benchmark strips code before it counts words, sentences and readability. It replaces inline code with one word, so that file paths do not distort the formulas.

For each pair, [dataset.toml](bench/dataset.toml) gives patterns for the facts that both versions must keep. The benchmark reports how many each version kept. A rewrite cannot win by dropping facts without showing it. When the work made something, such as a PR, the dataset also gives a pattern for its link.

## Limits

- The same author wrote the AES rules, the hand-written examples and the benchmark. Those scores show that the metrics move with the rules. They do not prove that AES text is clearer for readers. The live test and the outside checks (textstat and proselint) reduce this bias but do not remove it.
- The live test uses one model, 8 situations and 3 samples each.
- The bottom-line and fact patterns are regular expressions. After the first live run, we widened some of them to accept the same meaning in other words. For example, "Reply A, B or C" now counts as the question. The same patterns apply to both conditions.
- Readability formulas are weak on texts under 100 words, which most agent messages are. That is why the formula is one capped penalty out of six.
- The real test of clear text is a reader who can act on it. A study that asks people to act on before and after versions would be the next step.

## Layout

```text
docs/aes/
  README.md          this file
  spec.md            the standard
  prompt.md          the system prompt block
  research.md        sources, with links
  notes/             working research notes
  CHANGELOG.md       versions of the standard and its word lists
  .vale.ini          Vale config: AES for all text, AESAgent too for messages between agents
  vale/AES/          26 Vale rules for all text
  vale/AESAgent/     2 Vale rules for messages between agents
  examples/          9 before and after pairs
  bench/
    aes_bench.py     the benchmark (uv runs it with its dependencies)
    dataset.toml     the example pairs, with answer and fact patterns
    results.md       benchmark output on the examples
    live/            the live test: scenarios, generator, model outputs, results
```
