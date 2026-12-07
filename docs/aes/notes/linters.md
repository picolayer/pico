# Prose linters and readability formulas: notes for an agent-English linter and clarity benchmark

Researched 2026-12-07. I opened every source listed. Items marked **unverified** come only from search snippets, or their page would not load.

## 1. Vale

- **What it is:** a Go binary, MIT licence, about 6.5k stars. Repo: https://github.com/vale-cli/vale (formerly `errata-ai`). It handles Markdown, AsciiDoc, reStructuredText, HTML and more.
- **Maintenance:** very active. v3.30.0 came out 2026-12-05, v3.29.0 on 26 Nov and v3.28.1 on 19 Nov (https://github.com/vale-cli/vale/releases).
- **Install:** `brew install vale`, or a binary from GitHub Releases. Also available through `pip install vale`, `npm i -D @vale-cli/vale`, `go install` and `docker pull jdkato/vale`.
- **From a script:** `vale --output=JSON file.md` (`--output` accepts `CLI`, `line`, `JSON` or a template path). The JSON maps each file to a list of alerts: `{"README.md":[{"Action":{"Name":"replace","Params":["use"]},"Span":[9,15],"Check":"House.Terms","Message":"…","Severity":"error","Match":"utilize","Line":1,"Link":"","Description":""}]}`. Only `error` alerts make the exit code non-zero.
- **Docs:** `vale.sh/docs/*` now redirects to https://docs.vale.sh: /topics/styles, /topics/scopes.md, /topics/markup.md and /checks/<type>.md. The whole site is in one file at https://docs.vale.sh/llms-full.txt.

### Layout of a custom style
```ini
# .vale.ini
StylesPath = styles
MinAlertLevel = suggestion
Packages = Microsoft          # fetched by `vale sync`
[*.md]
BasedOnStyles = Vale, House
House.SomeRule = NO
```
- Rules live in `styles/<Name>/<Rule>.yml` and are addressed as `Name.Rule`. A subfolder adds a level, so `styles/House/dates/TimeFormat.yml` becomes `House.dates.TimeFormat`.
- `styles/config/` holds vocabularies, dictionaries and scripts (`config/scripts/*.tengo`), not rules.
- Keys common to all rules: `extends`, `message` (with a `%s` placeholder), `level` (`suggestion`, `warning` or `error`), `scope` (default `text`), and `link`.

### Check types (https://docs.vale.sh/topics/styles)
| `extends` | What it does | Main keys |
|---|---|---|
| existence | Flags a token that is present | `tokens`, `raw`, `ignorecase`, `nonword`, `exceptions`, `vocab` |
| substitution | Flags a token and offers its replacement | `swap` map, `ignorecase`, `matchcase`, `capitalize` |
| occurrence | Flags too many or too few of a token in a scope | `max`, `min`, `token` |
| repetition | Flags a token that repeats | |
| consistency | Flags a file that uses both of two forms | |
| conditional | Flags X when the Y it depends on is absent (for example, an acronym that is never defined) | |
| capitalization | Flags text that doesn't follow a case style | |
| metric | Evaluates a formula over counts and flags when a condition holds | `formula`, `condition` |
| readability | Flags text whose average grade is too high | `metrics`, `grade` |
| spelling | Spell-checks against Hunspell dictionaries | |
| sequence | Flags a token sequence with part-of-speech tags in a sentence | |
| script | Runs a Tengo program over each scoped block | `script` |

### Markdown scopes (https://docs.vale.sh/topics/scopes.md)
- **Block scopes:** `heading` (narrow it with `heading.h1`), `list` (li), `table.header`, `table.cell`, `table.caption`, `figure.caption`, `blockquote`, `alt`.
- **Inline scopes:** `link`, `code`, `strong`, `emphasis`.
- **Prose scopes:** `sentence`, `paragraph` (body paragraphs only), `summary`, `raw` (the markup source), `text`. `sentence` covers every kind of prose: paragraphs, headings, list items and table cells. `summary` is the prose as one block, without headings, code spans or code blocks.
- **Combining scopes:** `~` negates a scope (`~blockquote & ~heading`), `&` means AND, and a YAML list means OR.
- **Ignored by default:** "block and inline code are ignored by default". `IgnoredScopes` defaults to `tt, code, kbd`, and `SkippedScopes` defaults to `script, style, pre, noscript, iframe`. Front matter is not treated as a block.

### `metric` check (https://docs.vale.sh/checks/metric.md)
- **Count variables:** `characters`, `words`, `sentences`, `syllables`, `paragraphs`, `complex_words`, `long_words` (more than 6 characters), `polysyllabic_words` (more than 2 syllables), `quote_words`, `sentence_length_sd`, `list`, `blockquote`, `pre`, `heading.h{n}`.
- **Score variables (v3.23+):** `automated_readability`, `coleman_liau`, `dale_chall`, `flesch_kincaid`, `flesch_reading_ease`, `gunning_fog`, `lix`, `smog`.
- **Layout counts** (https://docs.vale.sh/topics/markup.md) read a block as written, for example `width`, `blank_before`, `first`, `last`, `heading_level`, `list_depth`, `list_item`, `row` and `cells`.
- **Scoping:** a metric rule measures the whole document unless it has a scope (v3.21+). With a scope, it measures each matching block, for example `scope: sentence` or `scope: 'doc(section:has(> h2))'` for a word budget per section.
- **Examples from the docs:**
  - `formula: (0.39 * (words / sentences)) + (11.8 * (syllables / words)) - 15.59` with `condition: "> 8.0"`.
  - `formula: round(automated_readability)` with `condition: ">= 10 && words >= 14"`.

### `readability` and `script` checks
- **`readability`:** `metrics` takes any of Gunning Fog, Coleman-Liau, Flesch-Kincaid, SMOG and Automated Readability. `grade` is the highest grade allowed. When you list several metrics, Vale averages them rather than taking the highest.
- **`script`:** Tengo reads the block as `scope` and returns `matches` as a list of `{begin, end, message?}`. The documented example counts paragraphs per section, flags a section with more than 3, and removes code fences before counting.

### Public packages (hub: https://vale.sh/hub/)
| Package | Repo | Notes |
|---|---|---|
| Microsoft | github.com/vale-cli/Microsoft | MIT. `SentenceLength.yml` is `extends: occurrence, scope: sentence, max: 30, token: \b(\w+)\b` |
| Google | github.com/vale-cli/Google | Google developer style |
| write-good, proselint, Joblint, alex | github.com/vale-cli/{write-good,proselint,Joblint,alex} | Ports of the original tools |
| Readability | github.com/vale-cli/readability | MIT. Thresholds: ARI > 8, Coleman-Liau > 9, Flesch-Kincaid > 8, Flesch Reading Ease < 70, Gunning Fog > 10, LIX > 35, SMOG > 10, plus `Polysyllables` |
| RedHat | github.com/redhat-documentation/vale-at-red-hat | MIT, Red Hat supplementary style guide |
| Relevant extras | PlainLanguage, GlobalEnglish, Prompts (lints AGENTS.md and CLAUDE.md), Markdown | Markdown ports markdownlint 0.42.2 and rumdl rules into Vale, MIT |
| AI tells | github.com/tbhb/vale-ai-tells (MIT, 137 prose rules, v1.37.0), github.com/krishnasunkam/vale-ai-tells | Hedging, filler, em dashes, puffery, "explainer" headings |

## 2. Other tools

| Tool | What it checks | Licence | Install | Run from a script and JSON | Last release |
|---|---|---|---|---|---|
| **proselint** (github.com/amperser/proselint) | Clichés, hedging, weasel words, redundancy, jargon, typography, sexism, skunked terms and more | BSD-3-Clause | `pip install proselint` (Python ≥3.10) | `proselint check f.md --output-format json` gives `result → {file: {diagnostics:[{check_path,message,pos,span,replacements}]}}`. Also has a Python API (`LintFile`) | 0.16.0, 2025-11-14 |
| **write-good** (github.com/btford/write-good) | passive, illusion, so, thereIs, weasel, adverb, tooWordy, cliches, eprime (off by default) | MIT | `npm i write-good` | `write-good *.md --parse`. No JSON flag. The JS API returns `[{index,offset,reason}]` | 1.0.8, 2021-02-16 (stale) |
| **alex** (github.com/get-alex/alex) | Insensitive or inconsiderate wording, profanity (retext-equality and retext-profanities) | MIT | `npm i -g alex` | `alex file.md`. Reads Markdown without its syntax. No JSON flag documented. The API returns a VFile with `messages` | 11.0.1, 2023-08-18 |
| **textlint** (github.com/textlint/textlint) | Pluggable rule framework for Markdown, text and HTML | MIT | `npm i -D textlint <rule>` | `npx textlint --format json f.md`. Formatters include json, checkstyle, junit, unix and tap. Exit 0 = clean, 1 = lint errors, 2 = crash. Config in `.textlintrc(.json)` | v16.1.4, 2026-11-30 |
| **textlint-rule-sentence-length** | Sentence length in **characters** (`max` default 100, `countBy` codeunits) | MIT | npm | | |
| **textlint-rule-no-dead-link** | Dead links, redirects, relative links. Needs the network, so it is unsuitable for an offline benchmark | MIT | npm | | |
| **textlint-rule-write-good** | Wraps write-good. Each check can be switched off | MIT | npm | | |
| **LanguageTool** (github.com/languagetool-org/languagetool) | Grammar, style and spelling in 25+ languages. Rules are XML patterns (`rules/en/grammar.xml`), regexps or Java classes | LGPL-2.1+ | `brew install languagetool` (needs openjdk@17; its service runs `languagetool-server` on port 8081), or the standalone zip | Server: `java -cp languagetool-server.jar org.languagetool.server.HTTPServer --config server.properties --port 8081`, then `curl -d language=en-US -d text=… localhost:8081/v2/check`. The response is `{software,language,matches:[{message,shortMessage,offset,length,replacements[{value}],context,sentence,rule{id,description,issueType,category{id,name}}}]}`. Request parameters include `enabledRules`, `disabledCategories`, `enabledOnly` and `level=picky`. The CLI jar has `--json` (per the usage text quoted on its forum in 2022, no line or column numbers). Python wrapper: `language_tool_python` 3.4.0. It takes plain text, so Markdown must be stripped first or sent through the `data` parameter | 6.8, 2026-05-05 (CHANGES.md and git tags) |
| **markdownlint-cli2** (github.com/DavidAnson/markdownlint-cli2) | Markdown syntax hygiene | MIT | `npm i -g markdownlint-cli2`, `brew install markdownlint-cli2`, or Docker | `markdownlint-cli2 "**/*.md"`, exit 0, 1 or 2. For JSON, set `"outputFormatters": [["markdownlint-cli2-formatter-json"]]` in `.markdownlint-cli2.jsonc`. Has `--fix` | v0.24.2 (commit 2026-11-20), bundles markdownlint 0.42.2 |
| **Hemingway Editor** (hemingwayapp.com) | Yellow: hard sentences. Red: very hard sentences. Blue: "weakeners" (adverbs, passive voice, qualifiers). Purple: words with simpler synonyms. Green: grammar (Plus only) | Proprietary | Web and desktop | I found no CLI or API (**unverified** that none exists). Its grade score uses ARI ("This tool leverages ARI"). Default target is grade 9. No numeric thresholds are published | n/a |

**markdownlint rules that relate to over-formatting** (https://github.com/DavidAnson/markdownlint/blob/main/doc/Rules.md):
- Headings: MD001 heading-increment, MD003 heading-style, MD024 no-duplicate-heading, MD025 single-h1, MD026 no-trailing-punctuation (`?` allowed by default), MD036 no-emphasis-as-heading, MD041 first-line-heading, MD043 required-headings (a heading template).
- Lists: MD004 ul-style, MD005 list-indent, MD007 ul-indent, MD029 ol-prefix.
- Other: MD013 line-length, MD033 no-inline-html, MD049 emphasis-style, MD050 strong-style.

None of these rules counts density, such as bullets or bold per 100 words. Density needs `customRules` or Vale.

### Simplified Technical English (ASD-STE100) checkers
- **The standard:** Issue 9 was published in January 2025. It has 53 writing rules and about 900 approved words. Procedural sentences are capped at 20 words and descriptive ones at 25. A paragraph has one topic and at most 6 sentences (https://en.wikipedia.org/wiki/Simplified_Technical_English). ASD owns the dictionary's copyright, so open-source checkers leave it out.
- **Boeing Simplified English Checker:** Windows, with a Word interface, sold through resellers. It checks sentence length (20 or 25 words), paragraph length, noun clusters, unapproved verb forms (passive, progressive, perfect, modal), vocabulary and part of speech, and Warning/Caution/Note blocks (https://www.boeing.com/company/simplified-english-checker).
- **Congree STE Checker:** commercial. It parses morphology and grammar and plugs into Word, Arbortext, XMetaL, Oxygen, FrameMaker and Confluence. Its page mentions no CLI (https://www.congree.com/en/ste-simplified-technical-english).
- **HyperSTE (Etteplan):** a plugin for Word, FrameMaker, Flare, Oxygen and XMetaL (idratherbewriting.com, 2017).
- **Acrolinx:** its blog says it "fully supports Simplified Technical English". The presets for Issues 6 to 8 are **unverified** because the support page returned 403.
- **TechScribe term checker:** LanguageTool with STE rule files. It runs locally on Java 17 and checks terms only. It claims precision 0.86 and recall 0.98 (https://simplified-english.co.uk/design.html).
- **Open-source options:**
  - **stelint:** PyPI 0.1.5 (2026-08-10), MIT, built on spaCy, Python ≥3.13. Its output is Vale-compatible. I did not open its repo.
  - **OneRead:** github.com/zorost/oneread, MIT. Python standard library only and regex-based. It covers the 53 rules without the dictionary and outputs SARIF and other formats. Very new, with 3 commits.
  - **biz-dfch-ste100vocab:** AGPL, vocabulary only (**unverified**).
  - I found **no Vale STE style.**

## 3. Readability formulas
W = words, S = sentences, Syl = syllables. Formulas are from the Wikipedia articles I opened, which cite the original papers.

| Formula | Equation | How to read the score |
|---|---|---|
| Flesch Reading Ease | 206.835 − 1.015(W/S) − 84.6(Syl/W) | 90–100 very easy (5th grade), 80–90 easy, 70–80 fairly easy, 60–70 plain English (8th–9th grade), 50–60 fairly difficult, 30–50 difficult (college), 10–30 very difficult (graduate), ≤10 professional. There is no lower bound |
| Flesch–Kincaid Grade | 0.39(W/S) + 11.8(Syl/W) − 15.59 | US school grade. There is no upper bound |
| Gunning Fog (1952) | 0.4[(W/S) + 100·(complex/W)] | Complex means 3+ syllables, not counting proper nouns, familiar jargon, compounds, or -es/-ed/-ing endings. Aim below 12 for a wide audience and below 8 for near-universal reading. Sample about 100 words |
| SMOG (McLaughlin 1969) | 1.0430·√(polysyllables × 30/S) + 3.1291 | A grade. Normed on 30-sentence samples; fewer sentences is "statistically invalid" |
| Coleman–Liau (1975) | 0.0588L − 0.296S′ − 15.8 | L = letters per 100 words, S′ = sentences per 100 words. Uses characters, not syllables |
| ARI (Senter & Smith 1967) | 4.71(chars/W) + 0.5(W/S) − 21.43 | Score ≈ grade (1 = kindergarten, 14 = college) |
| Dale–Chall | 0.1579·PDW + 0.0496·(W/S), plus 3.6365 if PDW > 5% | PDW = % of words not on the familiar-word list (769 words in 1948, 3,000 in the 1995 "New Dale–Chall" by Chall & Dale). ≤4.9 grade 4, 5–5.9 grades 5–6, 6–6.9 grades 7–8, 7–7.9 grades 9–10, 8–8.9 grades 11–12, ≥9 college |

### Limits
- **Surface proxies:** word length and sentence length stand in for meaning and syntax. Flesch (1949) warned that rewriting only to shorten words and sentences can make text harder to read (Wikipedia, "Readability").
- **Wrong population and missing factors:** the formulas were built for children's school books. They ignore differences between readers, as well as content, layout and retrieval aids (Redish, *ACM J. Computer Documentation* 24(3):132–137, 2000).
- **Sample size:** SMOG needs 30 sentences, Gunning about 100 words, and Dale–Chall several 100-word samples. textstat needs at least 3 sentences, and py-readability-metrics refuses texts under 100 words.
- **Weak agreement with readers:** across 15 traditional and 6 model-based metrics, the best traditional metric averaged rank 8.6, while model-based metrics took the top 4 (Belem et al., "Readability Reconsidered", arXiv 2510.15345, TSAR@EMNLP 2025).
- **Lists and code (my inference, not from a source):** bullets without a final period merge into one long "sentence", and code tokens inflate character and syllable counts. Strip code and score list items separately, or let Vale's scopes do it, because Vale skips code by default.

### Python libraries
- **textstat** (https://pypi.org/project/textstat/): 0.7.13 (2026-02-18), MIT.
  - Functions: `flesch_reading_ease`, `flesch_kincaid_grade`, `gunning_fog`, `smog_index`, `coleman_liau_index`, `automated_readability_index`, `dale_chall_readability_score`, `linsear_write_formula`, `spache_readability`, `mcalpine_eflaw`, `text_standard`, `syllable_count`, `lexicon_count`, `sentence_count`, `polysyllabcount`, `reading_time`, `set_lang`.
  - Syllables (from `backend/counts/_count_syllables.py`): it looks the word up in CMUdict and counts the stress-digit phonemes in the first pronunciation. For words not in CMUdict it falls back to Pyphen: `len(pyphen.positions(word)) + 1`.
  - It does not strip Markdown.
- **py-readability-metrics** (github.com/cdimascio/py-readability-metrics): 1.4.5 (2020-08-02), MIT, stale. Install with `pip install py-readability-metrics` and `python -m nltk.downloader punkt`. Usage: `Readability(text).flesch_kincaid().score` and `.grade_level`. Its `smog(all_sentences=True)` generalizes SMOG beyond 30 sentences.

## 4. Prior work on LLM output
- **Gencer, "Readability analysis of ChatGPT's responses on lung cancer"** (*Sci Rep* 14:17234, 2024): scored 80 questions × 10 runs with **textstat 0.7.3** across 9 formulas. Mean FRE was 40.52 ± 9.81 and mean FKGL 12.56 ± 1.66 (https://pmc.ncbi.nlm.nih.gov/articles/PMC11282056/). Many similar medical studies exist (**unverified** beyond this one).
- **Reinhart et al., "Do LLMs write like humans?"** (PNAS 122, e2422455122, 2025; arXiv 2410.16107): uses Biber features. Instruction-tuned models write a noun-heavy, informationally dense style, and they differ from humans more than base models do.
- **LMSYS "style control"** (Li, Angelopoulos, Chiang, 2024-08-29; https://lmsys.org/blog/2024-08-28-style-control/): the closest published **formatting-density** features. They are answer token length, number of markdown headers, number of bold elements and number of lists. Each is normalized as (a − b)/(a + b).
- **Zhang et al., "From Lists to Emojis"** (arXiv 2409.11704): preference models and LLM judges favour lists, bold, links and emojis. Less than 1% biased training data is enough to plant the bias.
- **Freeburg, "The Last Fingerprint"** (arXiv 2603.27006, 2026): across 12 models, instructions remove headers, bullets and bold, but em dashes remain at 0 to 9.1 per 1,000 words.
- **YapBench** (arXiv 2601.00624, 2026): YapScore is the number of characters a response runs over a curated baseline answer. It is the nearest thing to a reference-based "say less" metric.
- **Linters on LLM output:** I found no empirical study that ran Vale or proselint over LLM output. The Vale ai-tells packages are the practical prior art. The Thoughtworks Radar (Vol. 35, Nov 2026) puts Vale in "Assess", names ai-tells packages, and mentions Vale as a feedback sensor for coding agents.
- **Answer position or BLUF:** I found **no established metric.** The nearest work is lead/position bias in summarization (PoSum-Bench, EMNLP 2025, **unverified**), which you would have to build into your own harness.

## 5. Recommendation

**Three tools for a local, scriptable benchmark over Markdown files:**
1. **Vale (pin v3.30.0)** as the rule engine.
   - It is one binary with no runtime, gives JSON output, and understands Markdown scopes, so code is skipped.
   - `metric` already computes all 8 readability scores, and `script` covers anything structural.
   - It is MIT licensed and very active. Start from the Microsoft, PlainLanguage and ai-tells packages, and add a house style.
2. **textstat** in the benchmark harness, for corpus-level numbers per response: FKGL, FRE, ARI, Dale–Chall and words per sentence.
   - Strip code fences and markup first.
   - Report scores only for texts of at least 100 words, and only report SMOG for 30 or more sentences.
3. **markdownlint-cli2** (JSON formatter) for Markdown hygiene: MD001, MD003, MD004, MD024, MD025, MD026, MD036, MD041, MD043.
   - Alternative: Vale's `Markdown` package, so one engine handles everything.

**Skip for v1:**
- LanguageTool: heavy Java server, plain text only.
- write-good and alex: unmaintained, already ported to Vale.
- Hemingway: closed, no CLI.
- Commercial STE checkers: no CLI.

Mine proselint's word lists (BSD-3) and the STE rules for your rule ideas.

**Which Vale check fits each kind of rule:**

| Rule kind | Vale check | Sketch |
|---|---|---|
| Banned or flagged words (filler, hedges, AI tells, jargon) | `existence` | `tokens:` list, `ignorecase: true` |
| Preferred-word lists (utilize → use) | `substitution` | `swap:` map, which gives a fix in the JSON `Action` |
| Hedges per paragraph, spelling variants, undefined acronyms, heading case | `occurrence`, `consistency`, `conditional`, `capitalization` | |
| Patterns that depend on part of speech (nominalizations, "make a decision") | `sequence` | |
| Sentence length | `occurrence` | `scope: sentence`, `max: 25`, `token: \b(\w+)\b`, as Microsoft.SentenceLength does |
| Sentence length (v3.21+ alternative) | `metric` | `scope: sentence`, `formula: words`, `condition: "> 25"` |
| Paragraph length | `metric` | `scope: paragraph`, `formula: sentences`, `condition: "> 6"` (or `words > 120`) |
| Section budget | `metric` | `scope: 'doc(section:has(> h2))'`, `formula: words` |
| Formatting density | `metric` | Whole-document scope, e.g. `formula: (list + heading.h2 + heading.h3) / (words / 100)` |
| Nesting depth | `metric` | Layout count `list_depth` |
| Bold density | `occurrence` or `script` | No `strong` count variable is documented, so use `occurrence` on `scope: raw` with `token: '\*\*[^*]+\*\*'`, or a script |
| Answer first (BLUF) | `script` (Tengo) or the `first` layout count | For example, check that the first paragraph is short and comes before any heading or list |
| Grade level | `metric` | `scope: paragraph` or `summary`, `formula: flesch_kincaid` (or `automated_readability`), with a guard such as `&& words >= 100`. Prefer this to the `readability` check, which averages metrics over the whole document |
