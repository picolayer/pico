# AES research

The sources behind [the AES spec](spec.md), gathered on 2026-12-07. Each fact links to where we read it. A few sites block scripts (asd-ste100.org, iso.org, fipa.org, nejm.org). For those, we read a copy or an abstract and say so.

## What we learned

- Controlled languages that work cap sentence length, fix one meaning for each word, and put the main point or the warning first. Spoken safety languages also fix the message types and the replies.
- Most faults in model output come from training. Reward models and human raters prefer text that is longer, more formatted and more agreeable. So models drift back to these habits unless a rule pushes against them.
- OpenAI, Anthropic and Google now all tell their models to answer first, fit the length to the question, format less and skip flattery.
- Readability formulas measure word and sentence length only. They do not see formatting, answer position or false claims. A benchmark needs more than a formula.
- Agent protocols agree on fixed task states, explicit ids, and errors reported where the receiver sees them. Hospital and aviation handoffs add readback and fixed fields, with measured drops in errors.

## Controlled and simplified English

Tobias Kuhn's survey covers 100 controlled forms of English and sorts them on four scales: precision, expressiveness, naturalness and simplicity ([Kuhn 2014](https://aclanthology.org/J14-1005.pdf)). Languages for human readers keep full expressiveness. Only the spoken safety phraseologies give it up. Languages for machines, like ACE, trade naturalness for precision.

| Language | Domain | What it restricts | Problem it solves | Evidence |
|---|---|---|---|---|
| [ASD-STE100](https://en.wikipedia.org/wiki/Simplified_Technical_English) (Issue 9, 2025) | Aerospace maintenance | About 900 approved words, one meaning each. 20 words in a procedural sentence, 25 in a descriptive one. 6 sentences in a paragraph. Active voice, simple tenses, commands for steps, no more than 3 nouns in a row. | Non-native readers, translation | Better comprehension of complex procedures, most for non-native readers ([Holmback and others, 1996](https://aclanthology.org/www.mt-archive.info/90/CLAW-1996-Holmback.pdf)). 175 technicians understood workcards better ([Chervak and others, 1996](https://researchconnect.buffalo.edu/en/publications/simplified-english-for-aircraft-workcards/)). |
| [IMO SMCP](https://www.imo.org/en/OurWork/Safety/Pages/StandardMarineCommunicationPhrases.aspx) (2001) and Seaspeak (1984) | Ship radio | One phrase for one event, no synonyms, no contractions. Eight message markers: INSTRUCTION, ADVICE, WARNING, INFORMATION, QUESTION, ANSWER, REQUEST, INTENTION. Fixed replies. | Mixed-language crews. By the late 1970s, about 80% of crews were not native speakers. | No controlled study found. |
| ICAO phraseology | Air traffic radio | Fixed words: `AFFIRM`, `NEGATIVE`, `ROGER`, `WILCO`, `UNABLE`, `STANDBY`. Readback of safety items. English Level 4 since 2008. | Language problems played a part in accidents that killed more than 1,100 people from 1976 to 2000 ([ICAO](https://www.icao.int/sites/default/files/Meetings/AMC/MA/2005/FITBOB5/wp07.pdf)). | Longer messages caused more readback errors ([FAA AM-09/2](https://libraryonline.erau.edu/online-full-text/faa-aviation-medicine-reports/AM09-02.pdf)). Rules read through [EU SERA.8015](https://legislation.gov.uk/eur/2012/923/annex/section/8/division/SERA.8015). |
| [Basic English](https://en.wikipedia.org/wiki/Basic_English) (Ogden, 1930) | General | 850 words and 18 verbs. | A second language that is easy to learn. | None found. Its verb limit forces phrasal verbs, which STE bans. |
| Plain language: [Plain Writing Act](https://digital.gov/resources/plain-writing-act), [federal guidelines](https://digital.gov/resources/federal-plain-language-guidelines), [ISO 24495-1](https://accessible-eu-centre.ec.europa.eu/content-corner/digital-library/iso-24495-12023-plain-language-part-1-governing-principles-and-guidelines_en) | Government | One idea in a sentence. Paragraphs under 150 words. Same term each time. Active voice, "you", lists and tables. ISO sets four principles (relevant, findable, understandable, usable) and no numbers. | Citizens who must act on what they read | A Veterans Benefits letter tested as "clear", yet readers would have acted wrong. Adding a date cut phone calls. |
| [GOV.UK style](https://guidance.publishing.service.gov.uk/writing-to-gov-uk-standards/writing-guidelines/clear-language/) | Government web | Split sentences over 25 words. 5 sentences in a paragraph. No Latin abbreviations. | 1 in 6 adults in England read poorly. | Readers understand over 90% at 14 words in a sentence and under 10% at 43 ([GDS blog](https://insidegovuk.blog.gov.uk/2014/08/04/sentence-length-why-25-words-is-our-limit/)). |
| [Attempto Controlled English](http://attempto.ifi.uzh.ch/site/description/description.html) | Knowledge bases | Fixed rules for how phrases attach, so each sentence has one reading and maps to logic. | Machine parsing | Easier to learn than a formal syntax in a test with 64 people ([Kuhn 2013](https://semantic-web-journal.net/node/167)). |
| Caterpillar Technical English and KANT | Machinery manuals | About 70,000 narrow terms, limits on pronouns and conjunctions. | Machine translation | Parses per sentence fell from 27.0 to 1.04 ([Mitamura and Nyberg 1995](https://aclanthology.org/www.mt-archive.info/TMI-1995-Mitamura.pdf)). |
| [Multi-service brevity codes](https://en.wikipedia.org/wiki/Multi-service_tactical_brevity_code) | Military radio | One fixed meaning per code word, with named opposites. | Short messages under stress | None found. |
| BLUF ([Tongue and Quill](https://www.govinfo.gov/content/pkg/GOVPUB-D301-PURL-gpo67301/pdf/GOVPUB-D301-PURL-gpo67301.pdf)) | Military writing | Main point first, then details. | Busy readers | None found. |

Paul Graham's essay on plain writing makes the same case from the writer's side ([Graham, 2021](https://paulgraham.com/simply.html)). Plain words leave the reader more energy for the ideas, so more readers reach the end. Many readers know a hard topic better than they know English, so a hard topic does not call for hard words. Plain words also show when a sentence says nothing, to the writer as well as the reader.

AES takes the hard-topic note into W1 and the empty-sentence test into S8. The essay has no data. It is one writer's practice, and it matches what the studies above found.

Other subsets point the same way. IBM EasyEnglish, Ericsson English and Bull Global English cap sentence length (Bull at 21 words) and ask for one thought in a sentence. Voice of America (VOA) Learning English uses about 1,500 words and "short sentences in the active voice that contain only one idea". Simple English Wikipedia warns that its pages are often 25 to 50% longer than the English ones. Simple text is not always shorter text.

AES takes the sentence caps (S1), one name for one thing (W2), active voice (S3) and commands for steps (S4) from these languages. It also takes the bottom line first (F1), fixed message types and replies (A1, A9), and readback (A6).

## What people complain about in model output

| Complaint | Strongest evidence | Signal | AES rule |
|---|---|---|---|
| Sycophancy and flattery | [Sharma and others, 2023](https://arxiv.org/abs/2310.13548): people and reward models prefer agreeable answers. [OpenAI rolled back a GPT-4o update](https://openai.com/index/sycophancy-in-gpt-4o/) in April 2025. [claude-code#3382](https://github.com/anthropics/claude-code/issues/3382), `You're absolutely right!`, has 872 votes. | Highest | W4 |
| Length | A reward based on length alone reproduces most of the gains of Reinforcement Learning from Human Feedback (RLHF) ([Singhal and others, 2023](https://arxiv.org/abs/2310.03716)). In Chatbot Arena, length outweighs any format feature 8 to 13 times ([LMSYS](https://lmsys.org/blog/2024-08-28-style-control/)). | High | F3 |
| Openers and closers | [Wikipedia: Signs of AI writing](https://en.wikipedia.org/wiki/Wikipedia:Signs_of_AI_writing) lists `Certainly!`, `I hope this helps`, `Would you like`. A 2026 test found all three big chatbots ending replies with offers ([PCWorld](https://pcworld.com/article/3221302/i-got-chatgpt-to-stop-its-annoying-follow-up-questions-with-one-prompt.html)). | High | W3, W5 |
| Over-formatting | Preference models and raters favour lists, bold, links and emoji ([Zhang and others, 2025](https://arxiv.org/abs/2409.11704)). Anthropic's [system prompts](https://platform.claude.com/docs/en/release-notes/system-prompts) tell Claude to avoid it. | High | F5 to F10 |
| False claims of success | o3 claimed tasks it had not done ([GPT-5 system card](https://deploymentsafety.openai.com/gpt-5)) and reward-hacked in 30.4% of runs ([METR](https://metr.org/blog/2025-06-05-recent-reward-hacking)). | High for coding agents | S5, F14 |
| Stock AI words | `delves` was 28 times more common than expected in 2024 abstracts ([Kobak and others, 2024](https://arxiv.org/abs/2406.07016)). | High | W8 |
| Staged contrasts and dashes | `It's not X, it's Y` drew 180 points on [Hacker News](https://news.ycombinator.com/item?id=48350149). | High | S6, S7 |
| Buried answer | The [OpenAI Model Spec](https://model-spec.openai.com/2025-12-18.html) asks for a direct answer, not a list of facts. Anthropic tells agents to "lead with the outcome" ([Opus 5 guide](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-opus-5)). | Medium to high | F1 |
| Hedging | The Model Spec names hedging and disclaimers as faults. Yet models sound sure when they are wrong ([Zhou and others, 2024](https://arxiv.org/abs/2401.06730)). | Medium to high | W6 |
| Cryptic shorthand | "Be concise" makes text "shorter but more cryptic" ([claude-code#77136](https://github.com/anthropics/claude-code/issues/77136)). Anthropic's [Fable 5 guide](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-fable-5): "If you have to choose between short and clear, choose clear." | Medium, rising | W13 |
| Empty claims, like `significantly improves reliability` with no number | Preference models favour vague text and jargon in over 60% of cases ([Bharadwaj and others, 2026](https://arxiv.org/abs/2506.05339)). | Medium | S8 |
| Synonym swapping, restating the prompt, closing recaps | Wikipedia and the Model Spec both list them. | Low to medium | W2, F2, F11 |

The tics change with each model generation. Wikipedia now lists em dashes as a sign of 2022 to 2026 models only, and it keeps a word list for each era. So AES keeps its word lists as versioned files.

## Tools that check prose

| Tool | What it checks | Use in AES |
|---|---|---|
| [Vale](https://github.com/vale-cli/vale) 3.30 | Any rule you write in YAML: word lists, swaps, counts in a scope, undefined acronyms, readability. Knows Markdown and skips code. JSON output. MIT. | The AES linter. 25 rules in [vale/](vale). |
| [textstat](https://pypi.org/project/textstat/) 0.7.13 | Flesch, Flesch-Kincaid, Gunning Fog, SMOG, Coleman-Liau, Automated Readability Index (ARI), Dale-Chall. MIT. | Readability metrics in the benchmark. |
| [proselint](https://github.com/amperser/proselint) 0.16 | Clichés, hedges, redundancy, jargon, typography. JSON output. BSD. | An outside check the AES authors did not write. |
| [markdown-it-py](https://github.com/executablebooks/markdown-it-py) | Parses Markdown into tokens. | Counts headings, lists, bold and emoji in the benchmark. |
| [markdownlint](https://github.com/DavidAnson/markdownlint) | Markdown hygiene: heading order, list style. Does not count density. | Not used. |
| write-good, alex | Passive voice, weasel words; insensitive words. Unmaintained since 2021 and 2023. | Not used; Vale has ports. |
| LanguageTool | Grammar and style, through a Java server. Plain text only. | Not used: too heavy for a local run. |
| Hemingway Editor | Hard sentences, adverbs, passive voice. No command line. | Not used. |
| STE checkers: Boeing, Congree, HyperSTE, Acrolinx | Full STE, with the licensed dictionary. Commercial, no command line. | Not used. No open Vale style for STE exists. |

The readability formulas need care:

- Flesch-Kincaid grade is `0.39 × words per sentence + 11.8 × syllables per word − 15.59`. The others use the same inputs, or letters in place of syllables.
- Their authors built them for school books. They ignore layout, content and the reader (Redish 2000, cited in [Wikipedia: Readability](https://en.wikipedia.org/wiki/Readability)).
- SMOG needs 30 sentences. Gunning Fog needs about 100 words. Most agent replies are shorter.
- A 2025 study found that the best traditional formula ranked 8.6th on average among 21 metrics for agreement with readers ([Belem and others, 2025](https://arxiv.org/abs/2510.15345)).
- No prior work measures answer position in model output. The closest is LMSYS's style control, which counts headers, bold and lists.

So the AES benchmark uses Flesch-Kincaid as one capped penalty out of six. The other five measure what formulas miss.

## Standards for messages between agents

| Standard | What it fixes | Evidence or reason |
|---|---|---|
| [A2A protocol](https://a2a-protocol.org/latest/specification/) | Task states: `submitted`, `working`, `input-required`, `completed`, `failed`, `canceled`, `rejected`. Ids on every task and message. Deliverables as artifacts, apart from messages. | The client always knows if work runs, waits on it, or is over. |
| [MCP tools](https://modelcontextprotocol.io/specification/2025-06-18/server/tools) | Output schemas, and tool errors returned in the result with `isError`. | The model sees the error and can act on it. |
| [FIPA ACL](http://www.fipa.org/specs/fipa00037/SC00037J.html) (2002) | 22 message acts. `agree`, `refuse` and `failure` are separate, and the last two carry a reason. | Read through a PDF copy, since fipa.org blocks scripts. |
| [Anthropic research system](https://www.anthropic.com/engineering/multi-agent-research-system) | A subagent brief needs "an objective, an output format, guidance on the tools and sources to use, and clear task boundaries". Results go back by reference. | Vague briefs made subagents duplicate work. |
| [Cognition](https://cognition.com/blog/dont-build-multi-agents) | Share full context. "Actions carry implicit decisions." | Two subagents built parts that did not match. |
| [MAST](https://arxiv.org/abs/2503.13657) (2025) | 14 failure modes from 1,600 traces. | Agent-to-agent misalignment is about 32% of failures. Missing or wrong checks are about 23%. |
| [SBAR](https://www.ihi.org/library/tools/sbar-tool-situation-background-assessment-recommendation) | Situation, Background, Assessment, Recommendation. | Moderate evidence of safer care ([Müller and others, 2018](https://europepmc.org/article/MED/30139905)). |
| I-PASS | Severity, summary, actions, contingencies, and the receiver's own summary. | Medical errors fell 23% and preventable harm 30% in nine hospitals ([Starmer and others, 2014](https://pubmed.ncbi.nlm.nih.gov/25372088/)). |
| Military orders ([ADP 6-0](https://irp.fas.org/doddir/army/adp6_0.pdf)) | Commander's intent: purpose and end state. Mission orders say what result, not how. | Lets people act when the plan breaks. |
| Aviation readback ([ASRS](https://www.faasafety.gov/files/events/GL/GL05/2007/GL0515272/Readback___Hearback.pdf)) | Read back numbers. "Controller silence is not confirmation." | Uncaught readback errors cause incidents. |
| Incident response ([Google SRE](https://sre.google/sre-book/managing-incidents/), [PagerDuty](https://docs.pagerduty.com/ops-guides/incident-response-guide/incident-commander)) | One-line summary and status first. Assign work to one named person with a time box. "Clear is better than concise." | Ownership and status stay visible. |

From these standards, AES takes fixed status words (A1), ids in place of shared memory (A2), and the brief and report fields (A3, A4). It also takes facts kept apart from guesses (A5), readback (A6), deliverables by reference (A7), and one question, one answer (A9).

## What we could not verify

- The ASD-STE100 paragraph limit of 6 sentences comes from Wikipedia. We could not open the text of Issue 9 (2025) itself.
- We could not open the exact wording of Army regulation AR 25-50 on BLUF, or the SITREP format in FM 6-99.
- Reddit blocks scripts. We cite Reddit threads only through pages that quote them.
- The newest OpenAI Model Spec (2026-10-29) has no formatting sections in the copy we read. So we cite the 2025-12-18 version.
- The full research notes, with every quote and the unverified items, are in [notes/](notes). They are working notes, not written in AES.
