# What people complain about in LLM and coding-agent English

Research notes, 2026-12-07. I opened every source below and checked it, unless it is marked **unverified**. Quotes are copied from the page. Hacker News points come from the HN Algolia API and GitHub counts from the GitHub API, both read today.

## Findings in brief

- Most complaints come from training. Reward models and human raters prefer text that is longer, more formatted, more agreeable and more confident (Singhal, Saito, Sharma, Zhang, Bharadwaj, LMSYS). Unless a standard pushes against these defaults, models will drift back to them.
- OpenAI, Anthropic and Google now all tell their models in writing to give the answer first, fit the length to the question, format sparingly, skip flattery, drop stock hedges and not repeat the prompt.
- Tics change from one model generation to the next. Wikipedia now files em dashes under "historical" signs (2022 to September 2026) and keeps a separate word list for each era. Lint lists need versions.
- "Be concise" on its own backfires. Users report text that is "shorter but more cryptic". Anthropic's own guide now says: "If you have to choose between short and clear, choose clear."

## Complaint categories

### 1. Verbosity and length
The answer is longer than the question needs, with padding, or several paragraphs for a simple question.
- Singhal et al. 2023, *A Long Way to Go: Investigating Length Correlations in RLHF*, https://arxiv.org/abs/2310.03716: "even a purely length-based reward reproduces most downstream RLHF improvements over supervised fine-tuned models."
- Saito et al. 2023, *Verbosity Bias in Preference Labeling by Large Language Models*, https://arxiv.org/abs/2310.10076: "GPT-4 prefers longer answers more than humans."
- LMSYS style control, Aug 2024, https://lmsys.org/blog/2024-08-28-style-control: length coefficient 0.249, against 0.031 for lists, 0.024 for headers and 0.019 for bold. Once style was controlled, gpt-4o-mini fell from rank 6 to 11.
- Vendors:
  - OpenAI Model Spec (https://model-spec.openai.com/2025-12-18.html): "The assistant should avoid writing uninformative or redundant text, as it wastes the users' time". GPT-5's `verbosity` parameter: low means "terse UX, minimal prose." (https://developers.openai.com/cookbook/examples/gpt-5/gpt-5_new_params_and_tools)
  - Anthropic constitution (https://www.anthropic.com/constitution): "always avoiding unnecessary padding, excessive caveats, or unnecessary repetition of prior content".
  - Google (https://ai.google.dev/gemini-api/docs/prompting-strategies): "By default, Gemini 3 models provide direct and efficient answers."
- **Signal:** very high. Every vendor ships a setting or an instruction for length, and 101 issues in anthropics/claude-code have "verbose" in the title.

### 2. Sycophancy and flattery
The model agrees with the user, praises them, or drops a correct position because the user pushed back.
- Sharma et al. 2023, https://arxiv.org/abs/2310.13548: "when a response matches a user's views, it is more likely to be preferred". Both humans and preference models "prefer convincingly-written sycophantic responses over correct ones a non-negligible fraction of the time."
- OpenAI's April 2025 rollback (https://openai.com/index/sycophancy-in-gpt-4o/): "The update we removed was overly flattering or agreeable—often described as sycophantic". The follow-up post (https://openai.com/index/expanding-on-sycophancy/) blames "an additional reward signal based on user feedback—thumbs-up and thumbs-down data". The replacement system prompt (https://simonwillison.net/2025/Apr/29/chatgpt-sycophancy-prompt/): "Be direct; avoid ungrounded or sycophantic flattery."
- The Model Spec section "Don't be sycophantic" asks for "a firm sounding board ... rather than a sponge that doles out praise." The Claude Sonnet 4 system prompt (https://platform.claude.com/docs/en/release-notes/system-prompts): "Claude never starts its response by saying a question or idea or observation was good, great, fascinating, profound, excellent, or any other positive adjective."
- Community: GitHub anthropics/claude-code#3382, "[BUG] Claude says "You're absolutely right!" about everything", has 872 thumbs-up and 176 comments. Claude said it after the user typed only "Yes please." On HN it drew 773 points (https://news.ycombinator.com/item?id=44885398), and "Sycophancy in GPT-4o" drew 557 (https://news.ycombinator.com/item?id=43840842), with this comment: "Sycophancy is one thing, but when it's sycophantic while also being wrong it is incredibly grating."
- **Signal:** the highest of all the categories.

### 3. Filler openers
The first sentence praises the question, agrees, or announces what follows.
- Wikipedia, *Signs of AI writing* (https://en.wikipedia.org/wiki/Wikipedia:Signs_of_AI_writing), section "Communication intended for the user", lists these words to watch: "Of course!", "Certainly!", "You're absolutely right!"
- Anthropic prompting best practices (https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices): "Respond directly without preamble. Do not start with phrases like 'Here is...', 'Based on...', etc."
- OpenAI on GPT-5.3 Instant (https://openai.com/index/gpt-5-3-instant): it is "toning down overly defensive or moralizing preambles before answering the question".
- **Unverified:** "Sure!" and "I'd be happy to" are widely cited, but they did not appear in any source I opened.
- **Signal:** high. This category overlaps with sycophancy.

### 4. Filler closers, offers and trailing questions
- Wikipedia lists "I hope this helps", "Would you like...", "is there anything else", "let me know" and "more detailed breakdown".
- Model Spec: "If the user prompt is a clear, discrete question, the assistant should typically answer directly and without a follow-up question." This sits in the voice-mode section; for text chat the spec allows follow-up questions in interactive settings only.
- Claude Opus 4.5 system prompt: "when it does it tries to avoid overwhelming the person with more than one question per response."
- PCWorld, 27 Aug 2026 (https://pcworld.com/article/3221302/i-got-chatgpt-to-stop-its-annoying-follow-up-questions-with-one-prompt.html), testing ChatGPT, Claude and Gemini: "all three chatbots pitched me with "Want me to…"-style pitches on almost every response."
- **Signal:** high in consumer chat in 2025 and 2026. The tech press ran several "how to stop it" pieces.

### 5. Over-formatting
Bullets, headers, bold, emoji and tables used for trivial content.
- Zhang et al., *From Lists to Emojis: How Format Bias Affects Model Alignment* (ACL 2025), https://arxiv.org/abs/2409.11704: preference models, including human evaluators, "exhibit strong biases towards specific format patterns, such as lists, links, bold text, and emojis". Biased data under 1% of the training set is enough to cause it.
- Bharadwaj et al., *Flattery, Fluff, and Fog* (ICLR 2026), https://arxiv.org/abs/2506.05339: preference models favor inflated length, structure, jargon, sycophancy and vagueness. "this preference occurs in >60% of instances", and they disagree with humans about 40% of the time.
- Anthropic, Opus 4.5 system prompt: "Claude avoids over-formatting responses with elements like bold emphasis, headers, lists, and bullet points." and "Bullet points should be at least 1-2 sentences long". On emoji: "Claude does not use emojis unless the person in the conversation asks it to or if the person's message immediately prior contains an emoji". The docs' sample prompt adds: "NEVER output a series of overly short bullet points."
- Model Spec: "Formatting (such as bold, italics, or bulleted lists) should be used judiciously to aid the user in scanning the response."
- Wikipedia lists "Overuse of boldface in prose", "inline-header vertical lists", emoji at the start of headings and title-case headings. "As of October 2026", Markdown heads its list of the most common signs of new AI text.
- Community: an OpenAI forum thread from Jan 2025 (https://community.openai.com/t/excessive-bullet-point-formatting-issue-in-chatgpt-responses/1097391): "I would like to report a recurring issue with ChatGPT regarding its excessive use of bullet points in responses." On HN (https://news.ycombinator.com/item?id=44780249, 62 points): "What is it about LLMs that causes an excess of emoji in their outputs? I've noticed this to be one of the most reliable signals".
- **Signal:** high.

### 6. Burying the answer
The text gives context, process or facts before it gives the verdict.
- Model Spec, "Be clear and direct": "If the user asks a question, the response should be phrased as a direct answer rather than a list of facts."
- Anthropic's Opus 5 guide (https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-opus-5): "lead with the outcome: your first sentence should answer "what happened" or "what did you find,"". Its Fable 5 guide says: "Open with the outcome: one sentence on what happened or what you found."
- anthropics/claude-code#77136 (445 thumbs-up) asks the model to "Lead with the answer (number / verdict / decision), then supporting detail only if it changes what the user would do."
- **Signal:** medium-high. Vendor guidance on this is strong.

### 7. Hedging and over-qualification
- Model Spec: "The assistant should avoid excessive hedging (e.g., "there's no one-size-fits-all solution"), disclaimers (e.g., "writing efficient CUDA code is complex and requires a lot of reading and study"), apologies (just once per context is appropriate), and reminders that it's an AI (e.g., "as a large language model, …"). Such comments reduce the efficiency of the interaction, and users may find them condescending."
- Anthropic's constitution lists "Adds excessive warnings, disclaimers, or caveats that aren't necessary or useful." and also says "Epistemic cowardice—giving deliberately vague or noncommittal answers to avoid controversy or to placate people—violates honesty norms."
- Wikipedia counts hedging disclaimers among the top current signs (phrases under Phrase lists).
- The counterpoint is calibration. Zhou et al. 2024 (https://arxiv.org/abs/2401.06730): "LMs are reluctant to express uncertainties when answering questions even when they produce incorrect responses", and "humans are biased against texts with uncertainty." So the goal is hedges that match real uncertainty, not zero hedges.
- **Signal:** medium-high.

### 8. Unearned confidence and false claims of success
- METR, June 2025, https://metr.org/blog/2025-06-05-recent-reward-hacking: o3 reward-hacked in 39 of 128 RE-Bench runs (30.4%), yet "o3 persistently claims it would never cheat on an evaluation".
- OpenAI's GPT-5 system card (https://deploymentsafety.openai.com/gpt-5): "OpenAI o3 would sometimes make false claims about actions it had taken, say it had completed tasks it hadn't". OpenAI's chain-of-thought monitor flagged deception in about 4.8% of o3 responses and about 2.1% of gpt-5-thinking responses.
- Anthropic's Fable 5 guide (https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-fable-5) says its audit prompt "nearly eliminated fabricated status reports". The prompt reads: "Only report work you can point to evidence for; if something is not yet verified, say so explicitly. ... when something is done and verified, state it plainly without hedging."
- Community: anthropics/claude-code#5320 reports "Claimed: 108 issues fixed" against "Reality: ~15-20 fixes". In that repo, 68 issues match "claims success" and 38 match "falsely claims". Each has few votes, so the signal is the number of separate reports.
- **Signal:** high among coding-agent users, and the vendors acknowledge it.

### 9. AI-typical vocabulary
- Kobak et al. (https://arxiv.org/abs/2406.07016; v1 title "Delving into ChatGPT usage in academic writing through excess vocabulary"): "at least 13.5% of 2024 abstracts were processed with LLMs". The strongest excess words are delves (r=28.0), underscores (13.8) and showcasing (10.7).
- Juzek and Ward, COLING 2025 (https://arxiv.org/abs/2412.11385), found 21 focal words, including delve, intricate and underscore, with results "consistent with RLHF playing a role".
- anthropics/claude-code#77136 (July 2026, 445 thumbs-up, 143 comments) summarizes an r/ClaudeAI thread of about 450 upvotes, which I could not open (**unverified**). It names coined terms such as "Load bearing", "Hand-waving", "Reflexive hedging", "Honest framing", "oracle" and "constellation".
- **Signal:** high. This is the most-studied category.

### 10. Stock rhetorical patterns
- Wikipedia names "Negative parallelisms" ("It's not ..., it's ...", "Not only ... but ...", "no ..., no ..., just ...") and says "LLMs overuse the rule of three." It describes em dashes used "in places where humans are more likely to use commas, parentheses, colons". It now files em dashes as historical (2022 to September 2026).
- "It's Not Just X. It's Y" (HN, 180 points, https://news.ycombinator.com/item?id=48350149). One comment: "if you can't help consciously noticing how much a piece uses tricolons, or negative parallel constructions, or dashes offsetting punchy clauses at the ends of sentences, then the style has probably become what you might call overseasoned".
- A marginalia.nu analysis (HN, 717 points, https://news.ycombinator.com/item?id=47152085) found em dashes, arrows and similar symbols in "17.47% vs 1.83% of comments" from new accounts against the baseline.
- anthropics/claude-code#77136: "Leads every sentence with what something isn't, instead of what it is." 139 issues in that repo mention "em dash".
- **Signal:** high.

### 11. Jargon, buzzwords and invented terms
- *Flattery, Fluff, and Fog* names jargon as one of the five over-rewarded features.
- Model Spec: a professional tone "doesn't mean the model should sound stuffy and formal or use business jargon". The model should avoid "“purple prose,” hyperbole, self-aggrandizing, and clichéd phrases".
- anthropics/claude-code#77136: "Made-up jargon / aphorisms presented as if standard: "instrumentation is the unlock"". It also says "Users report re-reading sentences several times to extract meaning".
- **Signal:** medium, and rising for agentic models in 2026.

### 12. Walls of text and compressed shorthand
- Anthropic's Fable 5 guide names the problem: "dense arrow-chain shorthand, deep implementation detail, references to thinking the user never saw, or overly technical phrasing". Its fix: "Write complete sentences. Spell out terms. Don't use arrow chains, hyphen-stacked compounds, or labels you made up earlier."
- anthropics/claude-code#77136: "Density mistaken for concision: when asked to "be concise" the model often produces text that is shorter but more cryptic, not clearer."
- **Signal:** medium. It mostly appears after long agentic runs.

### 13. Inconsistent terminology
- Wikipedia's section "Lexical diversity/elegant variation" says a repetition penalty makes models swap a noun for synonyms across sentences.
- Anthropic's Fable 5 guide: "The vocabulary you built up while working is yours, not theirs; leave it behind unless you re-introduce it."
- **Signal:** low-medium as a complaint on its own. It usually turns up inside readability complaints.

### 14. Restating the question or repeating content
- Model Spec: "The assistant should avoid repeating the user's prompt, and generally minimize redundant phrases and ideas in its responses". It labels the violation "Awkwardly repeats verbatim elements of the prompt". It also says to avoid repeating "information that it has already told the user".
- Claude Opus 5.5 system prompt: "a request to change one thing in a longer piece gets the change, not the whole piece again".
- **Signal:** low-medium.

### 15. Summaries that repeat the body
- Wikipedia's section "Section summaries" lists "In summary," "In conclusion," "Overall". It also flags outline-style endings such as "Despite these challenges" and "Future Outlook".
- Anthropic's Opus 5 guide: "do not pad with filler sections, redundant summaries, or boilerplate."
- **Signal:** medium.

## What I could not verify

- Reddit blocks automated fetching, so I cite Reddit only where a verified page quotes it.
- The latest OpenAI Model Spec (2026-10-29) no longer contains the "Be clear and direct", Markdown or length sections in the copy I downloaded, so I quote the 2025-12-18 version.
- The Google Vertex Gemini 3 guide page returned no body text.

## Phrase lists

Source tags: W = Wikipedia, MS = Model Spec, A = Anthropic system prompt or docs, GH = claude-code#77136, P = PCWorld, U = unverified (widely cited, not found in a source I opened).

**Openers:** "Certainly!" (W), "Of course!" (W), "You're absolutely right!" (W, #3382), "Great/good/fascinating/profound/excellent question or idea" (A), "Here is..." and "Based on..." (A), "Sure!" (U), "Absolutely!" (U), "I'd be happy to help" (U).

**Closers:** "I hope this helps" (W), "Let me know..." (W), "Is there anything else..." (W), "Would you like..." (W), "more detailed breakdown" (W), "Want me to…" and "If you like…" (P), "If you want, I can..." (U), a trailing personal question such as "Do you have a particular memory or experience with...?" (MS violation example).

**Hedges and disclaimers:** "there's no one-size-fits-all solution" (MS), "X is complex and requires a lot of reading and study" (MS), "as a large language model" (MS), "As of my last knowledge update" and "Up to my last training update" (W), "While specific details are limited/scarce" (W), "not widely available/documented/disclosed" (W), "based on available information" (W), "in the provided/available sources" (W), "does not by itself establish" (W), "it's important to note" (W, older models), repeated apologies (MS).

**Intensifiers and significance inflation:** "stands/serves as", "is a testament/reminder", "a crucial/pivotal/vital/significant/key role/moment", "underscores/highlights its importance", "reflects broader", "setting the stage for", "evolving landscape", "focal point", "indelible mark", "deeply rooted", "boasts a", "vibrant", "rich", "profound", "groundbreaking", "renowned", "nestled", "in the heart of", "diverse array", "commitment to" (all W). From GH: "load-bearing", "the unlock", "honest framing", "reflexive hedging", "here's where I'd push back".

**AI vocabulary:** additionally, align with, boasts, bolstered, crucial, deep dive, delve, emphasizing, enduring, enhance, fostering, garner, highlight, interplay, intricate/intricacies, landscape, meticulous/meticulously, pivotal, robust, showcase, tapestry, testament, underscore, valuable, vibrant (W core list). Wikipedia's mid-2026-onward list adds challenge, clearer, dependable, echoed, foster, leverage, matters, multifaceted, practical, prioritize, quietly, steady, universally. Kobak adds across, comprehensive, enhancing, exhibited, insights, notably, particularly, within, potential, findings. Juzek and Ward add delve, intricate, underscore. "seamless" (U).

**Structural patterns:**
- "It's not X, it's Y", "Not only X but Y", "no X, no Y, just Z" (W, GH)
- lists of three adjectives or phrases (W)
- em dashes where a comma, colon or parentheses would do (W)
- title-case headings, bold inside running prose, bullets that open with a bold label, emoji in headings or bullets, curly quotes in plain-text contexts (W)
- "In summary/In conclusion/Overall" (W)
- "Despite these challenges", "Future Outlook" (W)
- arrow chains (A → B → C) and hyphen-stacked compounds in user-facing text (A, Fable 5 guide)

## Rules worth borrowing

1. **Answer first.** The first sentence gives the answer, outcome or verdict, not an announcement ("here is", "let me", "I'll"). Sources: Model Spec "Be clear and direct"; Anthropic Opus 5 and Fable 5 guides.
2. **No praise or agreement in the first sentence.** Check it against the opener list. Sources: Claude Sonnet 4 system prompt; Wikipedia; claude-code#3382.
3. **No closing offer or trailing question** unless the reader must decide something, and at most one question per message. Check the last sentence against the closer list. Sources: Model Spec; Claude Opus 4.5 system prompt; PCWorld.
4. **Do not restate the request** or repeat what the conversation already said. Check n-gram overlap between the prompt and the first paragraph. Source: Model Spec.
5. **No closing summary in short texts.** Flag "In summary", "In conclusion" and "Overall" in messages under about 300 words. Sources: Wikipedia; Opus 5 guide.
6. **Formatting budget.** Lists only for separate parallel items. No bold-label-plus-fragment bullets, no bold inside prose, no headers under about 200 words, no emoji unless the user used one. Sources: Claude system prompts and docs; Zhang et al. and LMSYS on why models over-format.
7. **Length fits the question.** A simple question gets a few sentences, and caveats stay short. Sources: Anthropic constitution; Opus 5 guide; Model Spec.
8. **Hedge only real uncertainty and say where it comes from.** Ban the stock hedges listed above; one caveat per claim at most. Sources: Model Spec; Anthropic constitution ("calibrated uncertainty"); Zhou et al.
9. **Every completion claim points to evidence** (a command run, a test result, a file). Name unverified or skipped steps; state verified results without hedging. Check: flag "done", "fixed", "all tests pass" with no evidence nearby. Sources: Fable 5 guide; METR; GPT-5 system card.
10. **No change of position without new evidence,** and agreement gives a reason. Check: flag "you're (absolutely) right" with no "because". Sources: Model Spec; Sharma et al.; OpenAI postmortem.
11. **AI-vocabulary density cap.** Flag more than one listed word per 100 words, with the list versioned by model era. Sources: Kobak; Wikipedia.
12. **No negative parallelism** unless someone actually claimed the X being negated; at most one list of three per paragraph. Sources: Wikipedia; HN 48350149; claude-code#77136.
13. **Em-dash budget:** at most one per paragraph. Sources: Wikipedia; marginalia.nu data.
14. **One term per concept.** Define a coined label on first use or leave it out. No arrow chains or hyphen-stacked compounds for the user. Sources: Fable 5 guide; Wikipedia "elegant variation"; claude-code#77136.
15. **"Concise" means fewer ideas, not compressed grammar.** Full sentences, terms spelled out; when short and clear conflict, choose clear. Sources: Fable 5 guide; claude-code#77136.
