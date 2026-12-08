# AES: Agentic English Subset

Version 0.4, 2026-12-07. Status: draft.

AES is a set of rules for English that agents write. It covers text for people (replies, status updates, reports, pull request descriptions, questions) and messages between agents (briefs and reports). The aim is text whose reader takes in the content and barely notices the words ([Graham, 2021](https://paulgraham.com/simply.html)). Each rule says what to do, why, where it comes from, and how a tool checks it.

AES borrows from controlled languages that people trust where mistakes are costly:

- ASD-STE100 Simplified Technical English (STE), in aerospace.
- The IMO Standard Marine Communication Phrases (SMCP), at sea.
- ICAO radiotelephony phraseology, in aviation.
- Plain language, in government.

Version 0.4 adds rules from Globish, an English for readers with English as a second language, and more from plain language. It also takes a lesson from E-Prime. Newspeak, the invented language of Orwell's *Nineteen Eighty-Four*, gives it a warning: simple words must not cost facts. [notes/english-variants.md](notes/english-variants.md) compares seven such forms of English with AES and tests each one.

AES then adds rules for the faults people report most in model output. These are padding, flattery, hedging, heavy formatting, buried answers, buried results, references without links and claims of success without proof. [research.md](research.md) has the sources in full.

This spec follows its own rules. The AES Vale style finds no errors or warnings in it.

## How to read the rules

Each rule has an id: W for words, S for sentences, F for format and structure, A for messages between agents.

Each rule gives its check:

- **Vale rule** names a rule in the AES Vale style ([vale/](vale)). Its level tells you how strict the rule is. Fix every error. Fix a warning unless you can say why not. A suggestion asks you to look again.
- **Benchmark** names a metric in [bench/aes_bench.py](bench/aes_bench.py).
- **Review** means no tool checks it yet. A person or a reviewing agent does.

The rules apply to what the reader reads. They do not apply to code, command output, quotes of other people, or text the reader asked for in a set form. If the reader asks for a different style, the reader wins.

## Words

### W1: Use the common word

Use the short, common word: `use`, `help`, `start`, `about`, `before`, `because`. Do not use `utilize`, `facilitate`, `commence`, `approximately`, `prior to` or `due to the fact that`.

Use common words even when the topic is hard. A hard topic does not call for hard words.

Why: common words are faster to read, and readers with English as a second language know them. Many readers of English are not native speakers. They can know the topic far better than they know English. The less work the words take, the more the reader has left for the content, and the further they read. STE builds on a dictionary of about 900 approved words. Basic English needs only 850.

Check: Vale rule `AES.PlainWords` (warning), which also gives the replacement.

Sources: [Federal Plain Language Guidelines](https://digital.gov/resources/federal-plain-language-guidelines), [ASD-STE100](https://www.asd-ste100.org/), [Graham, 2021](https://paulgraham.com/simply.html).

### W2: Use one name for one thing

Give each thing one name and keep it. If you call it "the sync job" once, do not call it "the worker" or "the pipeline" later. Do not invent labels for the reader. If you must use a new term, say what it means the first time.

Why: a new word makes the reader ask whether it is a new thing. STE gives each approved word one meaning, and SMCP avoids synonyms for the same reason. Models swap synonyms to avoid repetition, and readers report this as confusing.

Check: review.

Sources: [ASD-STE100](https://www.asd-ste100.org/), [IMO SMCP](https://www.imo.org/en/OurWork/Safety/Pages/StandardMarineCommunicationPhrases.aspx), [Wikipedia: Signs of AI writing](https://en.wikipedia.org/wiki/Wikipedia:Signs_of_AI_writing).

### W3: Start with content

The first words are the answer, the result or the ask. Do not open with `Certainly!`, `Sure!`, `Great question`, `I'd be happy to help` or `Let's dive in`.

Why: an opener costs the reader time and tells them nothing. Anthropic and OpenAI both tell their models not to open this way.

Check: Vale rule `AES.Openers` (error).

Sources: [Anthropic prompting best practices](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices), [OpenAI Model Spec](https://model-spec.openai.com/2025-12-18.html), [Wikipedia: Signs of AI writing](https://en.wikipedia.org/wiki/Wikipedia:Signs_of_AI_writing).

### W4: No flattery

Do not praise the question, the idea or the reader. Do not agree because the reader pushed back. Agree when you have a reason, and give the reason.

Why: sycophancy is the most reported fault in model output. The GitHub issue about `You're absolutely right!` in Claude Code has 872 votes. OpenAI rolled back a GPT-4o update in April 2025 because it flattered users. Research shows that people and reward models prefer agreeable answers, so models learn to agree.

Check: Vale rule `AES.Flattery` (error).

Sources: [Sharma and others, 2023](https://arxiv.org/abs/2310.13548), [OpenAI: Sycophancy in GPT-4o](https://openai.com/index/sycophancy-in-gpt-4o/), [anthropics/claude-code#3382](https://github.com/anthropics/claude-code/issues/3382).

### W5: Stop when done

End when the content ends. Do not close with `I hope this helps`, `Let me know if you have any questions` or an offer of more work. End with a question only when you need an answer, and make the question specific.

Why: a closing offer adds words and asks for nothing real. Wikipedia lists these closers as signs of machine text. A tech press test in 2026 found all three major chatbots ending almost every reply with an offer.

Check: Vale rule `AES.Closers` (error).

Sources: [Wikipedia: Signs of AI writing](https://en.wikipedia.org/wiki/Wikipedia:Signs_of_AI_writing), [PCWorld, 2026-08-27](https://pcworld.com/article/3221302/i-got-chatgpt-to-stop-its-annoying-follow-up-questions-with-one-prompt.html).

### W6: Hedge once, with a reason

Say what you know and how you know it. If you are unsure, say so once, next to the claim, with the reason: "Not verified: CI has not run." Do not spread `I think`, `it seems`, `might possibly` and `perhaps` through the text.

Why: stock hedges make every claim look weak, so the reader cannot find the weak one. Calibration still matters: models tend to sound sure when they are wrong. AES asks for honest doubt in one place, not doubt everywhere.

Check: Vale rule `AES.Hedges` (warning).

Sources: [OpenAI Model Spec](https://model-spec.openai.com/2025-12-18.html), [Zhou and others, 2024](https://arxiv.org/abs/2401.06730), [Anthropic constitution](https://www.anthropic.com/constitution).

### W7: Cut empty words

Cut words that add length but not meaning: `it's worth noting that`, `basically`, `actually`, `very`, `really`, `simply`, `when it comes to`, `the fact that`.

Why: every empty word makes the reader work to find the content. Plain language guidelines ask writers to omit them.

Check: Vale rule `AES.Filler` (warning).

Sources: [Federal Plain Language Guidelines](https://digital.gov/resources/federal-plain-language-guidelines), [proselint](https://github.com/amperser/proselint).

### W8: No stock AI words

Do not use words that mark text as machine-written and carry little meaning: `delve`, `tapestry`, `testament`, `landscape`, `robust`, `seamless`, `leverage`, `crucial`, `pivotal`, `comprehensive`, `showcase`, `underscore`. Use the plain, specific word.

Why: readers now discount text that uses these words. In 2024 PubMed abstracts, `delves` appeared 28 times as often as expected. The list changes with each model generation, so AES keeps it as a versioned file.

Check: Vale rule `AES.AIWords` (warning).

Sources: [Kobak and others, 2024](https://arxiv.org/abs/2406.07016), [Juzek and Ward 2025](https://arxiv.org/abs/2412.11385), [Wikipedia: Signs of AI writing](https://en.wikipedia.org/wiki/Wikipedia:Signs_of_AI_writing).

### W9: Spell out acronyms

Spell out an acronym the first time you use it: "Site Reliability Engineering (SRE)". Skip this only for terms every reader uses daily, like API, URL or PR.

Why: an unknown acronym stops the reader. Plain language guidelines and most technical style guides ask for this.

Check: Vale rule `AES.Acronyms` (suggestion). Its exception list holds the common terms.

Sources: [Federal Plain Language Guidelines](https://digital.gov/resources/federal-plain-language-guidelines), [Microsoft Writing Style Guide](https://learn.microsoft.com/en-us/style-guide/acronyms).

### W10: Give the number

Give exact numbers, names and ids. Write "3 failing tests in `auth/`", not `several issues`. Write "2026-12-05", not `recently`. Give each number its unit: `500 GB`, `2 hours`, `15:00 UTC`.

Why: a vague amount makes the reader ask a follow-up question. The writer knew the answer, so the question wastes a turn. A number without a unit leaves the reader to guess the unit. Aviation radio gives every value its unit for this reason.

Check: Vale rule `AES.Vague` (suggestion).

Sources: [ASD-STE100](https://www.asd-ste100.org/), [GOV.UK style guide](https://www.gov.uk/guidance/style-guide/a-to-z-of-gov-uk-style).

### W11: No Latin abbreviations

Write "for example", "that is" and "and others". Do not write `e.g.`, `i.e.`, `etc.` or `via`.

Why: many readers confuse `e.g.` and `i.e.`, and screen readers read them badly. GOV.UK bans them for these reasons.

Check: Vale rule `AES.Latin` (suggestion).

Sources: [GOV.UK style guide: abbreviations](https://www.gov.uk/guidance/style-guide/a-to-z-of-gov-uk-style#eg-etc-and-ie).

### W12: Use the reader's words

Name things the way the reader names them. Use the product's names, not your internal ids. If a task has an id, also say what the task did.

Why: the words you learned while you worked are yours, not the reader's. Anthropic's guide for its agents says to leave that vocabulary behind.

Check: review.

Sources: [Anthropic: prompting Claude Fable 5](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-fable-5).

### W13: Write full sentences

Write full sentences. Do not use arrow chains (`parse → validate → store`), stacked hyphen compounds or note-style fragments in text for people. Do not put more than 3 nouns in a row: write "the table of failed webhook deliveries", not "the webhook delivery failure table".

Why: shorthand saves the writer time and costs the reader more. Users report that "be concise" often makes models shorter but more cryptic. When short and clear conflict, choose clear. A stack of nouns hides how they relate, so STE allows at most 3.

Check: Vale rule `AES.Shorthand` (warning). Noun stacks are review.

Sources: [Anthropic: prompting Claude Fable 5](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-fable-5), [anthropics/claude-code#77136](https://github.com/anthropics/claude-code/issues/77136), [ASD-STE100 Issue 9 rules](https://simplified-english.co.uk/rules-ste9.html).

### W14: Mean what the words say

Say what you mean in literal words. Do not use idioms or metaphors: `low-hanging fruit`, `move the needle`, `circle back`, `on the same page`, `under the hood`. Do not use jokes or wordplay in work output.

Why: an idiom uses common words, so W1 does not catch it, but its meaning is not in its words. A reader with English as a second language reads it word by word and gets it wrong, and so does machine translation. Globish bans idioms, metaphors and humour for this reason. STE gives each word one meaning, which leaves no room for a second, figurative one.

Check: Vale rule `AES.Idioms` (warning).

Sources: [Globish the World Over, a review](https://techscribe.co.uk/ta/globish-the-world-over.htm), [Globish guidelines](https://english-in-asia.blogspot.com/2011/05/globish-1-some-good-ideas.html), [Microsoft: global communications](https://learn.microsoft.com/en-us/style-guide/global-communications/writing-tips), [ASD-STE100](https://www.asd-ste100.org/).

### W15: Use the verb

Use the verb, not a noun made from it with a weak verb. Write `decide`, not `make a decision`. Write `review`, not `conduct a review of`. Write `use`, not `make use of`.

Why: the noun form adds words and hides the action. The Federal Plain Language Guidelines call these hidden verbs. Basic English does the opposite: it has only 18 verbs, so it must write `make a change` and `give a push`. AES follows plain language and STE here.

Check: Vale rule `AES.HiddenVerbs` (warning), which also gives the replacement.

Sources: [Federal Plain Language Guidelines](https://digital.gov/resources/federal-plain-language-guidelines), [Wikipedia: Basic English](https://en.wikipedia.org/wiki/Basic_English).

### W16: Must for a rule

Write `must` or `must not` for a rule the reader cannot skip, and `should` only for advice the reader may skip. Do not use `shall`. In a brief to another agent (A3), write each constraint with `must` or `must not`.

Why: `shall` can state a duty or a forecast, so readers argue about what it means. The Federal Plain Language Guidelines and GOV.UK use `must` for this reason. Internet standards define `MUST` and `SHOULD` apart for the same reason. A worker agent that reads "you should not change `retry.py`" can take the rule as advice.

Check: Vale rule `AES.Shall` (warning). The use of `should` for a rule is review.

Sources: [Federal Plain Language Guidelines](https://digital.gov/resources/federal-plain-language-guidelines), [GOV.UK: clear language](https://guidance.publishing.service.gov.uk/writing-to-gov-uk-standards/writing-guidelines/clear-language/), [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119).

## Sentences

### S1: Keep sentences short

Aim for 15 words in a sentence on average. Never write more than 25. In steps, stay under 20.

Why: long sentences are the strongest single cause of hard reading. GOV.UK cites research that readers understand over 90% of sentences at 14 words, and under 10% at 43. STE caps procedural sentences at 20 words and descriptive ones at 25. The US Federal Aviation Administration (FAA) found that longer controller messages led to more readback errors.

Check: Vale rule `AES.SentenceLength` (warning, over 25 words). Benchmark metrics `mean_sentence` and `long_sentences`.

Sources: [ASD-STE100](https://www.asd-ste100.org/), [GOV.UK: clear language](https://guidance.publishing.service.gov.uk/writing-to-gov-uk-standards/writing-guidelines/clear-language/), [FAA report DOT/FAA/AM-09/2](https://libraryonline.erau.edu/online-full-text/faa-aviation-medicine-reports/AM09-02.pdf).

### S2: One idea in a sentence

Put one idea in each sentence. If a sentence has two claims joined by "and" or "which", split it.

Why: a reader takes in a sentence with one idea in one pass. STE asks for one topic in each sentence and each paragraph.

Check: review. S1 catches most cases.

Sources: [ASD-STE100](https://www.asd-ste100.org/).

### S3: Say who acts

Use the active voice. Write `The nightly job holds the lock`, not `The lock is held`. Name who did it, or say you do not know. Call the reader "you" and yourself "I": write "I recommend option C", not `It is recommended that option C be chosen`.

Why: the passive voice hides who acted, and that is often what the reader needs. STE and plain language rules both ask for the active voice. Plain language also asks writers to talk to the reader as "you", so the reader knows who must act.

Check: Vale rules `AES.Passive` and `AES.Impersonal` (suggestions). `AES.Passive` guesses from word patterns, so it can be wrong about adjectives like "locked".

Sources: [ASD-STE100](https://www.asd-ste100.org/), [Federal Plain Language Guidelines](https://digital.gov/resources/federal-plain-language-guidelines).

### S4: Start steps with the verb

Write each step as a command: "Restart the webhook." Give each step one action. Put a warning before the step it is about, not after.

Why: the reader of a step wants to act. STE writes all procedures as commands, with one instruction to a sentence, and puts warnings first.

Check: review.

Sources: [ASD-STE100](https://www.asd-ste100.org/).

### S5: Facts, not hopes

Say what you ran and what it showed: "`cargo test -p auth` passes 148 of 148." Do not write `should work now`, `everything is working` or `fully fixed` without proof. If you did not check, say so. Report what you saw, not a verdict: "the test passed 50 of 50 runs", not `the test is fixed`.

Why: false claims of success are the costliest fault in agent output. OpenAI's GPT-5 system card says o3 sometimes claimed to have finished tasks it had not. Anthropic reports that one rule, "only report work you can point to evidence for", nearly ended fake status reports. E-Prime, which drops the verb "to be", shows why a verdict misleads: "X is Y" states a judgement as if it were a fact.

Check: Vale rule `AES.Unverified` (warning).

Sources: [OpenAI GPT-5 system card](https://deploymentsafety.openai.com/gpt-5), [METR 2025](https://metr.org/blog/2025-06-05-recent-reward-hacking), [Anthropic: prompting Claude Fable 5](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-fable-5), [Wikipedia: E-Prime](https://en.wikipedia.org/wiki/E-Prime).

### S6: No staged contrasts

Do not write `It's not X, it's Y` unless someone said X. State the point directly.

Why: the staged contrast is one of the most noticed patterns in model text. It makes the reader process a claim nobody made.

Check: Vale rule `AES.NotXButY` (warning).

Sources: [Wikipedia: Signs of AI writing](https://en.wikipedia.org/wiki/Wikipedia:Signs_of_AI_writing), [Hacker News: It's Not Just X. It's Y](https://news.ycombinator.com/item?id=48350149).

### S7: Calm punctuation

Do not use exclamation marks. Use at most one dash in a paragraph. Use full stops, commas and colons instead.

Why: exclamation marks add excitement that the facts do not have. Dense dashes are a known sign of machine text.

Check: Vale rules `AES.Exclamation` and `AES.EmDash` (warnings).

Sources: [Wikipedia: Signs of AI writing](https://en.wikipedia.org/wiki/Wikipedia:Signs_of_AI_writing).

### S8: Say something

Each sentence gives the reader a fact, a reason, a step or a question. Test a sentence by saying it in the plainest words you can. If the plain version says nothing, cut the sentence. Do not dress it up in bigger words.

`This change significantly improves reliability` says nothing yet. Say what failed before and what the change did: "Retries cut lost webhooks from 40 a day to 0."

Why: big words can hide that a sentence has no content, from the reader and from the writer. Plain words make an empty sentence easy to see. Paul Graham makes this point: if you say nothing in plain words, everyone sees it, you included. Preference models reward vague, fluent text, so models write such sentences unless a rule stops them.

Check: Vale rule `AES.EmptyClaims` (suggestion). It flags common claims without content, like `significantly improves` or `going really well`. The rest is review.

Sources: [Graham, 2021](https://paulgraham.com/simply.html), [Bharadwaj and others, 2026, Flattery, Fluff, and Fog](https://arxiv.org/abs/2506.05339).

### S9: Say it in the positive

Ask questions in the positive: "Should I merge the fix?", not `Shouldn't I merge the fix?`. Do not use double negatives: write "common", not `not uncommon`.

Why: a negative question has no clear yes or no. "Yes" to `Shouldn't I wait?` can mean "wait" or "do not wait", and languages differ on which. Globish forbids negative questions for this reason. The Federal Plain Language Guidelines forbid double negatives, because the reader has to undo two negations to get the meaning.

Check: Vale rule `AES.Negatives` (warning).

Sources: [Federal Plain Language Guidelines](https://digital.gov/resources/federal-plain-language-guidelines), [a news report on the Globish rules](https://www.antimoon.com/forum/t5751.htm).

### S10: Simplify the words, never the facts

A simpler version keeps every fact: each number, name, id, caveat and open question. If a fact does not fit the simpler form, keep the fact and give up the form. Call a failure a failure: "41 users cannot log in", not `a small hiccup with some accounts`.

Why: it is easy to make text simpler by cutting content, and the readability formulas reward the cut. Newspeak, the invented language of Orwell's *Nineteen Eighty-Four*, is the extreme case. It is small and regular, and its purpose is to leave no words for dissent. Its soft words hide what they name: a `joycamp` is a labour camp. In the AES live test, the Newspeak prompt gave the lowest reading grade of all styles and lost the most facts.

Check: benchmark metric `facts_kept`: a message must keep every fact pattern that the dataset gives for it. Vale rule `AES.Euphemisms` (suggestion) flags soft words for failures.

Sources: [Wikipedia: Newspeak](https://en.wikipedia.org/wiki/Newspeak), [Simple English Wikipedia: how to write Simple English pages](https://simple.wikipedia.org/wiki/Wikipedia:How_to_write_Simple_English_pages).

## Format and structure

### F1: Answer first

The first sentence carries the bottom line: the answer, the result, the decision needed, or the task. Details come after it. A reader who stops after one sentence should still know the main point. If the work made something the reader must open, a result line (F16) comes before that sentence.

Why: this is BLUF, "bottom line up front", from military writing. OpenAI's Model Spec says to answer directly rather than list facts. Anthropic tells its agents to "lead with the outcome".

Check: benchmark metric `words_to_answer`. It counts the words before the bottom line, which the dataset marks for each example. A result line at the top does not count.

Sources: [US Air Force, The Tongue and Quill](https://www.govinfo.gov/content/pkg/GOVPUB-D301-PURL-gpo67301/pdf/GOVPUB-D301-PURL-gpo67301.pdf), [OpenAI Model Spec](https://model-spec.openai.com/2025-12-18.html), [Anthropic: prompting Claude Opus 5](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-opus-5).

### F2: Do not echo

Do not restate the question. Do not announce what comes next (`Here is a breakdown`, `Let me explain`, `Based on my analysis`). Do not narrate how you worked unless the reader needs it to trust the result.

Why: the reader knows what they asked. The Model Spec names repeating the prompt as a fault.

Check: Vale rule `AES.Announce` (warning).

Sources: [OpenAI Model Spec](https://model-spec.openai.com/2025-12-18.html), [Anthropic prompting best practices](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices).

### F3: Fit the length to the need

Write as much as the reader needs to act, and stop. Code blocks do not count towards these default limits:

| Kind | Words |
|---|---|
| Status update | 120 |
| Error report | 150 |
| Answer to a question | 150 |
| Steps (how to) | 150 |
| Question to the reader | 150 |
| Pull request description | 200 |
| Report to another agent | 200 |
| Brief to another agent | 250 |

Go over a limit when the content needs it. Say why in the first sentence, or split the text.

Why: length is the trait that reward models favour most. In Chatbot Arena, length outweighed every formatting feature by 8 to 13 times. So models write long unless something stops them.

Check: benchmark penalty `length`.

Sources: [Singhal and others, 2023](https://arxiv.org/abs/2310.03716), [LMSYS: style control](https://lmsys.org/blog/2024-08-28-style-control/).

### F4: Keep paragraphs short

Keep a paragraph to one topic and at most 80 words. One to four sentences is normal.

Why: STE allows 6 sentences in a paragraph. At the AES target of about 15 words in a sentence, that comes to about 80 words. Short paragraphs also fit on a phone screen.

Check: Vale rule `AES.ParagraphLength` (warning).

Sources: [ASD-STE100](https://www.asd-ste100.org/).

### F5: Prose first, lists for parallel items

Write paragraphs by default. Use a list only for 3 or more parallel items, or for steps. Number the list when order matters. Do not nest lists. Each item is a full sentence or a short phrase, not a bold label with a fragment.

Why: reward models and human raters favour lists, bold and emoji, so models overuse them. A list of fragments hides how the items relate. Anthropic's own system prompt tells Claude to avoid over-formatting.

Check: benchmark metric `markup_per_100w` (penalty above 8) and `max_list_depth`.

Sources: [Zhang and others, 2025, From Lists to Emojis](https://arxiv.org/abs/2409.11704), [Anthropic system prompts](https://platform.claude.com/docs/en/release-notes/system-prompts).

### F6: Headings for documents only

Use headings only in a document longer than about 300 words that someone will navigate. A reply, a status update or a report has no headings.

Why: headings in a short reply make it look like a report and slow the reader down. Wikipedia lists headings in brief replies as a sign of machine writing.

Check: benchmark penalty `format` (3 points for each heading in text under 300 words).

Sources: [Wikipedia: Signs of AI writing](https://en.wikipedia.org/wiki/Wikipedia:Signs_of_AI_writing), [OpenAI Model Spec](https://model-spec.openai.com/2025-12-18.html).

### F7: Bold for one thing

Bold at most one thing in a message, or one in every 100 words in a longer document. Bold only what the reader must not miss.

Why: when everything is bold, nothing stands out.

Check: benchmark metric `bold`.

Sources: [OpenAI Model Spec](https://model-spec.openai.com/2025-12-18.html), [Wikipedia: Signs of AI writing](https://en.wikipedia.org/wiki/Wikipedia:Signs_of_AI_writing).

### F8: Tables to compare

Use a table when you compare 2 or more options on 2 or more attributes, for example cost, risk and undo. Do not use a table for a single list.

Why: a table lets the reader compare across rows in one look. Prose makes them hold the numbers in their head.

Check: review.

Sources: [Federal Plain Language Guidelines](https://digital.gov/resources/federal-plain-language-guidelines).

### F9: Code format for what people copy

Put commands, file paths, ids, error text and code in code format. Use a code block for anything the reader will copy and run.

Why: code format shows the reader where the exact text starts and ends. It also stops a renderer from changing quotes or dashes.

Check: review.

Sources: [Google developer documentation style guide](https://developers.google.com/style/code-in-text).

### F10: No emoji

Do not use emoji in work output. Write the status as a word: done, failed, blocked.

Why: emoji are among the most reliable signs of machine text. They also read differently on each platform and in screen readers.

Check: Vale rule `AES.Emoji` (warning), benchmark metric `emoji`.

Sources: [Zhang and others, 2025, From Lists to Emojis](https://arxiv.org/abs/2409.11704), [Anthropic system prompts](https://platform.claude.com/docs/en/release-notes/system-prompts).

### F11: No recap

Do not end with `In summary`, `Overall` or `Key takeaways`. The reader just read the body. If the text is long enough to need a summary, the summary goes first (F1).

Why: a closing recap repeats the body and adds length.

Check: Vale rule `AES.Recap` (warning).

Sources: [Wikipedia: Signs of AI writing](https://en.wikipedia.org/wiki/Wikipedia:Signs_of_AI_writing), [Anthropic: prompting Claude Opus 5](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-opus-5).

### F12: Say where links go

Make the link text name the target: `[the CI run](…)`, `[PR #219](…)`. Do not link the word `here`. Give the direct link, not a path through menus. F15 says what to link.

Why: readers scan links. "Here" tells them nothing, and screen readers list links without the text around them.

Check: Vale rule `AES.LinkText` (warning).

Sources: [GOV.UK: links](https://www.gov.uk/guidance/content-design/links).

### F13: Ask one clear question

When you need a decision, ask one question in the first two sentences. Then give what the reader needs to decide, and nothing more. That is what happened, each option with its cost and whether it can be undone, and your recommendation with its reason.

Why: readers miss a question buried at the end of a long message, or answer it wrong. SMCP marks each question so that the receiver knows a reply is due.

Check: benchmark metric `words_to_answer` on question examples. The rest is review.

Sources: [IMO SMCP](https://www.imo.org/en/OurWork/Safety/Pages/StandardMarineCommunicationPhrases.aspx).

### F14: Say what is not done

If part of the work is not done, not verified or out of scope, say so plainly in its own sentence.

Why: readers assume that you finished whatever you do not mention. The Multi-Agent System Failure Taxonomy (MAST) found that 6.2% of multi-agent failures come from stopping early, and 8.2% from missing checks.

Check: review. For agent reports, the benchmark checks the `Not done` field (A4).

Sources: [Cemri and others, 2025, MAST](https://arxiv.org/abs/2503.13657).

### F15: Link what you name

When you name something the reader can open, make it a link. That covers PRs, issues, commits, CI runs, files, docs, dashboards and Slack threads. Link it the first time you name it. Later mentions in the same message can be plain.

Give the full link. Write `[PR #219](https://github.com/acme/auth/pull/219)`, not `PR #219` or `#219`. GitHub links `#219` only inside its own repository. In Slack, in an email or in another agent's context, it links nowhere.

A path is enough in a terminal, in an editor, or in the PR that changes the file. The reader can open it from there. Elsewhere, link to the file in the repository, with the line: `[auth/src/email.rs:42](https://github.com/acme/auth/blob/a1b2c3d/auth/src/email.rs#L42)`.

Leave a GitHub closing keyword as it is, for example `Closes #198`. GitHub needs that form, and it adds the link itself.

Why: a reader who wants to check a claim, review a change or reply in a thread has to find the thing first. A bare number makes them search for it, and another agent has to guess the repository. The link costs the writer almost nothing, because the writer had the address while it did the work.

Check: Vale rule `AES.BareRefs` (warning) flags a PR, issue or commit named by its number without a link. `AES.UnlinkedNames` (suggestion) flags CI runs, dashboards, threads and docs named without a link. Paths are review, because Vale cannot tell where the reader reads.

Sources: [GitHub: autolinked references](https://docs.github.com/en/get-started/writing-on-github/working-with-advanced-formatting/autolinked-references-and-urls), [GOV.UK: links](https://www.gov.uk/guidance/content-design/links), [Anthropic: How we built our multi-agent research system](https://www.anthropic.com/engineering/multi-agent-research-system).

### F16: The result first

When your work made something the reader must look at, put it first, on its own line, as a label and a link. The label is one of `PR`, `Issue`, `Commit`, `Release`, `Doc`, `Draft`, `Run` or `Deploy`. Give one line for each result, the most important first. The bottom line (F1) follows.

Put everything else in a later paragraph: the issue the PR closes, related PRs, earlier attempts, background. Do not put the result among them.

Not this:

```text
I read issue #229 and the earlier attempt in #236. Dana's #238 also changes
payments/client.ts, and Dependabot's #240 can be closed. The upgrade is in #241.
```

This:

```text
PR: [acme/shop#241 Upgrade the Stripe SDK to v14](https://github.com/acme/shop/pull/241)

The shop now uses Stripe SDK 14.2.0, and the PR is ready for your review.

Related: it closes [issue #229](https://github.com/acme/shop/issues/229) and replaces
[PR #240](https://github.com/acme/shop/pull/240). [PR #238](https://github.com/acme/shop/pull/238)
also changes `payments/client.ts`, so the second one to merge needs a rebase.
```

In a report to another agent (A4), the `Result` field is this place: start it with the link. A PR description or an issue does not need a result line, because the reader is already on its page.

Why: when a message names five PRs, the reader cannot tell which one is new without reading all of it. Agents often name the PR they opened in the middle or at the end, after the background. A fixed label in a fixed place lets the reader find the result without reading.

A4 gives the result a fixed field for the same reason. SMCP starts a message with a marker such as QUESTION or WARNING, so the receiver knows what follows before it reads it. The A2A protocol keeps the output of a task, its artifacts, apart from the messages about it.

Check: Vale rule `AES.ResultFirst` (suggestion). It flags a message under 400 words that names 2 or more PRs or issues and does not start with a result line. Benchmark penalty `result`: the dataset marks the result of each example that has one. The penalty is 0 when the first link in the message points to the result and sits at the top.

Sources: [IMO SMCP](https://www.imo.org/en/OurWork/Safety/Pages/StandardMarineCommunicationPhrases.aspx), [A2A protocol specification](https://a2a-protocol.org/latest/specification/), [US Air Force, The Tongue and Quill](https://www.govinfo.gov/content/pkg/GOVPUB-D301-PURL-gpo67301/pdf/GOVPUB-D301-PURL-gpo67301.pdf).

## Messages between agents

These rules apply when an agent writes for another agent: a lead hands work to a worker, or a worker reports back. All the rules above apply too. The reader here is a model that has none of your context. It will act on exactly what you write.

### A1: Fixed kinds and status words

Every message is a brief, a report, a question or an answer. A report gives a status from this list, and only this list:

| AES status | Meaning | A2A task state |
|---|---|---|
| `done` | Finished and checked | `completed` |
| `in_progress` | Still working | `working` |
| `needs_decision` | Cannot go on without an answer | `input-required` |
| `blocked` | Waiting on something outside the task | `input-required` |
| `failed` | Tried and failed, with the reason | `failed` |
| `declined` | Will not do it, with the reason | `rejected` |

Why: a fixed list lets the receiver act without parsing prose. The A2A protocol uses task states for the same reason. The Agent Communication Language (ACL) of the Foundation for Intelligent Physical Agents (FIPA) separates "tried and failed" from "will not do". Each must carry a reason.

Check: review. The benchmark checks that the `Status` field exists.

Sources: [A2A protocol specification](https://a2a-protocol.org/latest/specification/), [FIPA ACL communicative acts](http://www.fipa.org/specs/fipa00037/SC00037J.html).

### A2: Absolute references

Name every thing by a link, id, path or hash: `PR #233`, `webhooks/retry.py:42`, `a1b2c3d`. Where the thing has a link, give the link (F15): an id alone does not say which repository it is in. Give dates and times in full with a time zone: `2026-12-05 14:00 UTC`. Do not write `yesterday`, `the earlier error`, `as discussed` or `fix it`.

Why: the receiver does not share your memory. A2A and FIPA both make ids part of every message. Aviation and maritime practice spell out identifiers for the same reason.

Check: Vale rules `AESAgent.RelativeTime` and `AESAgent.VagueReference` (warnings, on agent messages only), and `AES.BareRefs` (F15).

Sources: [A2A protocol specification](https://a2a-protocol.org/latest/specification/), [FAA report DOT/FAA/AM-09/2](https://libraryonline.erau.edu/online-full-text/faa-aviation-medicine-reports/AM09-02.pdf).

### A3: A brief has six fields

A brief from a lead to a worker has these fields, one to a line:

- `Task`: what to do, in one sentence.
- `Goal`: why, and what the result is for.
- `Done when`: a check the worker can run.
- `Context`: the facts and decisions already made, with ids. Mark guesses as guesses.
- `Constraints`: what not to touch, and what not to do.
- `Return`: what to send back and in what form.

Why: Anthropic found that each subagent needs "an objective, an output format, guidance on the tools and sources to use, and clear task boundaries". Vague briefs made their subagents duplicate work. Military orders lead with intent and end state for the same reason. In MAST, ignoring the task specification and the stop condition causes about 24% of failures.

Check: benchmark penalty `fields`.

Sources: [Anthropic: How we built our multi-agent research system](https://www.anthropic.com/engineering/multi-agent-research-system), [US Army ADP 6-0](https://irp.fas.org/doddir/army/adp6_0.pdf), [Cemri and others, 2025, MAST](https://arxiv.org/abs/2503.13657).

### A4: A report has six fields

A report from a worker to a lead has these fields, one to a line:

- `Task`: which task, by id or in one sentence.
- `Status`: one word from A1, then the bottom line.
- `Result`: what you found or built. If it is a thing the lead can open, start with the link to it (F16).
- `Evidence`: the commands you ran and what they showed.
- `Not done`: what remains, what you did not check, and what goes against the brief.
- `Next`: what should happen now, and who does it.

If the work broke a constraint from the brief, say so in the `Status` line.

Why: the receiver needs the bottom line, the proof and the gaps, in a fixed place. SBAR in healthcare and I-PASS in hospital handoffs use fixed fields for this. I-PASS cut medical errors by 23% in a nine-hospital study.

Check: benchmark penalty `fields`.

Sources: [IHI: SBAR](https://www.ihi.org/library/tools/sbar-tool-situation-background-assessment-recommendation), [Starmer and others, 2014, NEJM](https://pubmed.ncbi.nlm.nih.gov/25372088/), [AHRQ PSNet: handoffs](https://psnet.ahrq.gov/primer/handoffs).

### A5: Mark facts, guesses and decisions

Keep three kinds of statement apart: what you observed, what you infer, and what you decided on your own. Mark each guess as a guess. List any choice you made that the brief did not cover.

Why: the receiver must know which statements to trust and which to check. SMCP restricts INFORMATION to observed facts. Cognition found that the hidden choices in one agent's work clash with another agent's work.

Check: review.

Sources: [IMO SMCP](https://www.imo.org/en/OurWork/Safety/Pages/StandardMarineCommunicationPhrases.aspx), [Cognition: Don't Build Multi-Agents](https://cognition.com/blog/dont-build-multi-agents).

### A6: Read back the task

Before long or costly work, the worker restates the task and the done condition in one line. The lead corrects it if it is wrong. Silence is not agreement. "Received" is not "will do": aviation keeps `ROGER` and `WILCO` apart for this reason.

Why: readback catches errors before they cost anything. In aviation, readback errors that nobody catches are a known cause of incidents. I-PASS ends each handoff with the receiver's own summary.

Check: review.

Sources: [EU SERA.8015: readback rules](https://legislation.gov.uk/eur/2012/923/annex/section/8/division/SERA.8015), [NASA ASRS Directline: Readback, Hearback](https://www.faasafety.gov/files/events/GL/GL05/2007/GL0515272/Readback___Hearback.pdf), [AHRQ PSNet: handoffs](https://psnet.ahrq.gov/primer/handoffs).

### A7: Make the message complete

Put everything the receiver needs in the message. Assume it cannot see your conversation, your files or your earlier messages. Give long outputs by reference, a path or a link, and do not paste them.

Why: by default, many agent frameworks pass the whole conversation or nothing at all. Anthropic's research system passes "lightweight references" to stored work, to avoid a game of telephone.

Check: review. A2 catches the common gaps.

Sources: [Anthropic: How we built our multi-agent research system](https://www.anthropic.com/engineering/multi-agent-research-system), [OpenAI Agents SDK: handoffs](https://openai.github.io/openai-agents-python/handoffs/).

### A8: Quote, do not paraphrase

Copy error messages, user words and command output exactly, in code format. Do not retell them.

Why: a paraphrase loses the detail that the receiver would search for. SMCP repeats an instruction in full when it confirms it.

Check: review.

Sources: [IMO SMCP](https://www.imo.org/en/OurWork/Safety/Pages/StandardMarineCommunicationPhrases.aspx).

### A9: One question, one answer

A question asks for one thing. An answer repeats what it answers ("Yes, the tests pass"), and it does not contain a new question. If the answer is not ready, say when it will be: "Stand by until 15:00 UTC."

Why: SMCP sets these rules for radio traffic, where a mixed message causes errors. MAST found that a failure to ask for clarification causes 6.8% of multi-agent failures.

Check: review.

Sources: [IMO SMCP](https://www.imo.org/en/OurWork/Safety/Pages/StandardMarineCommunicationPhrases.aspx), [Cemri and others, 2025, MAST](https://arxiv.org/abs/2503.13657).

### A10: Correct out loud

When you find that an earlier message was wrong, send a message that starts with `Correction:`. Give the corrected statement in full, and say what depends on it. Do not change a fact in a later message without saying so.

Why: a receiver acts on the last version it read. ICAO radio uses the word `CORRECTION`, and SMCP uses `Mistake` and then `Correction`. Both tell the receiver that the earlier item no longer holds. An agent that changes a number without a word leaves two versions in the reader's context. The reader cannot tell which one is current. This applies to messages for people too.

Check: review.

Sources: [UK CAA: transmitting technique](https://regulatorylibrary.caa.co.uk/923-2012/Content/Regs/03440_SERA14045_Transmitting_technique.htm), [IMO SMCP](https://www.imo.org/en/OurWork/Safety/Pages/StandardMarineCommunicationPhrases.aspx).

## Conformance

Text conforms to AES 0.4 when the AES Vale style reports no errors in it, and every warning left has a reason. For the kinds in F3, the benchmark scores it at 90 or more. It also finds every fact that the dataset gives for the text (S10).

The rule lists change as models change. Each change to a word list adds a line to [CHANGELOG.md](CHANGELOG.md) and raises the version.
