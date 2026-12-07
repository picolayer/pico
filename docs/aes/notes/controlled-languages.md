# Controlled and simplified English: facts for an agent-writing standard

Compiled 2026-12-07. I opened every listed source unless a fact is marked **unverified**. Several official sites blocked automated fetches: asd-ste100.org, iso.org, alssa.mil and armypubs. In those cases, the source used instead is named.

## Overview: Kuhn 2014 survey and the PENS scheme
- T. Kuhn, *Computational Linguistics* 40(1), 2014, surveys 100 controlled natural languages (CNLs) based on English, from 1930 on. They form "a single scattered cloud" between natural English and formal logic.
- PENS classifies a CNL on 4 dimensions, each scored 1–5: Precision, Expressiveness, Naturalness, Simplicity. English is P1E5N5S1. Propositional logic is P5E1N1S5.
- Each CNL also gets property codes:
  - Goal: C = comprehension, T = translation, F = formal representation.
  - Medium: W = written, S = spoken. D = domain-specific.
  - Origin: A = academia, I = industry, G = government.
- Classes from the survey's table:
  - Plain Language, VOA Special English and IBM EasyEnglish: P1E5N5S1.
  - ICAO, FAA and CAA phraseology and SEASPEAK: P2E1N3S2.
  - ASD-STE, Caterpillar Technical English (CTE), Ericsson English and Basic English: P2E5N5S1.
  - Attempto Controlled English (ACE): P4E3N4S3. PENG: P5E3N4S3.
- Pattern: languages for human readers keep full expressiveness (E5). Only spoken safety phraseologies drop to E1. Languages for machines gain precision (P4–P5).
- Sources: https://aclanthology.org/J14-1005.pdf · https://arxiv.org/abs/1507.01701

## ASD-STE100 Simplified Technical English (aerospace)
- **Maintainer:** ASD's STE Maintenance Group. The work began in 1979 and first came out in 1986 as AECMA Simplified English. It is free of charge since 2013.
- **Current issue:** Issue 9, 15 January 2025, now a "Standard for Technical Documentation". It has 53 rules in 9 sections.
- **Dictionary:** about 900 approved words, plus technical nouns and verbs that each user defines.
- **Reach:** 64% of Issue 8 users were outside aerospace and defence.
- **Restrictions** (Issue 9 rule numbers):
  - 1.1–1.3: use only approved words. Use each one only as the given part of speech and only with its approved meaning ("one word, one meaning").
  - 2.1: noun clusters of no more than 3 nouns.
  - 3.2: allowed verb forms are the infinitive, imperative, simple present, simple past and simple future, plus the past participle as an adjective.
  - 3.5: "-ing" forms only in technical nouns.
  - 3.6: active voice. Descriptive text may use the passive only when the agent is unknown.
  - 9.3: no phrasal verbs.
  - 5.1: **20 words maximum** in procedural sentences.
  - 5.2: one instruction per sentence, unless the actions happen together.
  - 5.3: use the imperative.
  - 5.5: notes give information, not instructions.
  - Descriptive text: **25 words per sentence and 6 sentences per paragraph**, one topic each. These figures come from Wikipedia and were not checked against the Issue 9 text.
  - 7.1–7.3 (safety): state the risk level (WARNING or CAUTION), start with a clear command, then explain the risk.
  - 8.1: no semicolons.
- **Problem it solves:** non-native maintenance readers, and translation.
- **Evidence:**
  - Boeing and University of Washington, CLAW 1996, 130 students.
    - On the complex procedure, the Simplified English version brought significantly better comprehension and better location of content.
    - Non-native speakers "consistently benefited the most". The simple procedure showed no effect.
    - In a translation test with 38 people, the Simplified English versions gave a better style match and fewer minor omissions.
  - Chervak, Drury and Ouellette, 1996: 175 technicians. Comprehension "significantly improved", most for difficult workcards and non-native readers.
  - Stewart, 1998: no significant difference.
- Sources: https://en.wikipedia.org/wiki/Simplified_Technical_English · https://www.tcworld.info/e-magazine/column/asd-ste100-issue-9-setting-a-standard-for-technical-documentation · https://simplified-english.co.uk/rules-ste9.html · https://aclanthology.org/www.mt-archive.info/90/CLAW-1996-Holmback.pdf · https://researchconnect.buffalo.edu/en/publications/simplified-english-for-aircraft-workcards/

## Seaspeak and IMO SMCP (maritime)
- **Seaspeak:**
  - Created 1982–83 in the UK. Reference Manual published in 1984.
  - Goals: concise, unambiguous, **no more than 2 propositions per message**, and constant checking back.
  - A marker opens each message. "Over" ends a transmission and "Out" ends the exchange.
  - Why it was needed: about 80% of crews were native English speakers in the 1960s, and about 80% were not by the late 1970s.
  - The 1988 IMO adoption date is **unverified**.
- **SMCP:**
  - IMO resolution A.918(22), November 2001. It replaced the 1977 Standard Marine Navigational Vocabulary.
  - STCW requires officers of the watch on ships of 500 GT or more to use it.
- **Restrictions** (A.918(22)):
  - It is "a simplified version of maritime English" that reduces "grammatical, lexical and idiomatic varieties to a tolerable minimum".
  - Avoid synonyms and contracted forms.
  - Give fully worded answers to yes/no questions.
  - Use **one phrase for one event**.
  - Under stress, use block language that drops "the, a/an, is/are".
- **Responses:**
  - "Yes…" or "No…" followed by the phrase in full.
  - "Stand by" plus the time until the information will be available.
  - "No information" when it cannot be obtained.
  - To an INSTRUCTION or ADVICE, answer "I will/I will not…" followed by the instruction in full.
- **Corrections:** "Mistake… Correction…". Numbers are spoken digit by digit.
- **Message markers.** They are optional and spoken before the message.
  - INSTRUCTION: "by a Regulation". It needs a sender with full authority. The recipient complies unless there are safety reasons, which must be reported.
  - ADVICE: "by a Recommendation". The recipient decides.
  - WARNING: danger. It needs immediate attention.
  - INFORMATION: "restricted to observed facts".
  - QUESTION: an answer is expected.
  - ANSWER: "should not contain another question".
  - REQUEST: asks for something to be arranged or provided. It is never used for navigation.
  - INTENTION: announces the sender's own next navigational action, e.g. "INTENTION. I will reduce my speed."
- **Evidence:** no controlled effectiveness study found.
- Sources: https://imo.org/en/OurWork/Safety/Pages/StandardMarineCommunicationPhrases.aspx · https://lnx.scmncamogli.org/oldsite/frasi_inglesi.pdf (text of A 22/Res.918) · https://encyclopedia.com/humanities/encyclopedias-almanacs-transcripts-and-maps/seaspeak · https://oceanservice.noaa.gov/facts/seaspeak.html

## ICAO aviation phraseology ("Airspeak")
- **Maintainer:** ICAO, through Doc 4444 (PANS-ATM, readback in §4.5.7.5), Annex 10/11 and Doc 9432 (radiotelephony manual). I could not open Doc 4444 or Doc 9432. The facts below come from EU SERA, which writes them into EU law.
- **FAA phraseology** has more than 300 fixed sentence patterns. Plain English is allowed when no pattern fits (Kuhn).
- **Readback (SERA.8015):**
  - **Always read back:** route clearances; runway entry, landing, take-off, hold-short, crossing and taxi clearances; altimeter settings, SSR codes and new frequencies; level, heading and speed instructions.
  - The controller must "take immediate action to correct any discrepancies".
- **Standard words:**
  - AFFIRM means yes. NEGATIVE means no.
  - ROGER = "received all of your last transmission", which is not agreement.
  - WILCO = "understand… and will comply".
  - Also: UNABLE, STANDBY, SAY AGAIN, WORDS TWICE.
- **Language proficiency:**
  - In force since 5 March 2008.
  - 6-level scale. **Level 4 is the minimum.**
  - Retest every 3 years at Level 4 and every 6 years at Level 5.
  - Rated criteria: pronunciation, structure, vocabulary, fluency, comprehension, interactions (checking, confirming, clarifying).
- **Problem it solves:** from 1976 to 2000, "more than 1100 airline passengers and crew lost their lives" in accidents where language contributed.
- **Evidence:** FAA report DOT/FAA/AM-09/2 (51 hours of en-route radio).
  - Longer messages caused more omissions and more substitution and transposition errors in readbacks.
  - It recommends **no more than 3 aviation topics per transmission**.
  - It also says: send route clearances alone, spell identifiers, and use no slang.
- Sources: https://legislation.gov.uk/eur/2012/923/annex/section/8/division/SERA.8015 · https://regulatorylibrary.caa.co.uk/923-2012/Content/Regs/03440_SERA14045_Transmitting_technique.htm · https://www.icao.int/sites/default/files/Meetings/AMC/MA/2005/FITBOB5/wp07.pdf · https://libraryonline.erau.edu/online-full-text/faa-aviation-medicine-reports/AM09-02.pdf

## Basic English (C. K. Ogden)
- Ogden, 1930. An international auxiliary language and a way into English.
- 850 words: 100 operations, 400 general things, 200 picturable things, 100 qualities and 50 opposites.
- Only 18 verbs (put, take, give, get, come, go, make, keep, let, do, be, seem, have, may, will, say, see, send). The resulting phrasal verbs are what STE bans (rule 9.3).
- Critic Rudolf Flesch: "It's not basic, and it's not English." No effectiveness study found.
- Sources: https://en.wikipedia.org/wiki/Basic_English · https://en.wiktionary.org/wiki/Appendix:Basic_English_word_list

## Plain Language: Plain Writing Act, federal guidelines, ISO 24495-1
- **Plain Writing Act 2010 (P.L. 111-274):** writing must be "clear, concise, well-organized". Federal agencies must train staff, name a senior official, and report every year.
- **Federal Plain Language Guidelines (2011):**
  - "Express only one idea in each sentence."
  - Paragraphs "no more than 150 words in three to eight sentences", never more than 250 words.
  - Use *must* for requirements. *Shall* is ambiguous: it can state an obligation or a prediction.
  - Use one term consistently, with no synonyms.
  - No double negatives.
  - Test with paraphrase, usability and A/B tests.
  - Evidence (agency report): Veterans Benefits Administration (VBA) readers called a letter clear, yet several would have taken the wrong action.
- **ISO 24495-1:2023 (ISO/TC 37):**
  - Plain language means readers "can easily find what they need, understand what they find, and use that information". This definition is quoted from the International Plain Language Federation.
  - 4 principles: relevant, findable, understandable, usable.
  - **No numeric limits.**
- Sources: https://digital.gov/resources/plain-writing-act · https://digital.gov/resources/federal-plain-language-guidelines · https://accessible-eu-centre.ec.europa.eu/content-corner/digital-library/iso-24495-12023-plain-language-part-1-governing-principles-and-guidelines_en

## Style guides with hard limits
- **GOV.UK:**
  - Split sentences "over 25 words".
  - Paragraphs of "no more than 5 sentences".
  - No negative contractions.
  - Use *must* for legal requirements, *need* for steps and *can* for options.
  - "1 in 6 adults in England have very poor literacy skills."
  - A GDS blog cites Ann Wylie: comprehension is above 90% at a 14-word average and below 10% at 43 words.
- **Microsoft:**
  - Link no more than three clauses with "and/or/but" (better: two).
  - Keep "that/who" and articles.
  - One word per concept and one concept per word.
  - No modifier stacks.
- **Google:**
  - No more than 2 nouns modifying a noun.
  - Replace ambiguous pronouns.
  - Use the exact same term each time.
  - State the condition before the instruction.
  - Use the present tense.
- Sources: https://guidance.publishing.service.gov.uk/writing-to-gov-uk-standards/writing-guidelines/clear-language/ · https://insidegovuk.blog.gov.uk/2014/08/04/sentence-length-why-25-words-is-our-limit/ · https://learn.microsoft.com/en-us/style-guide/global-communications/writing-tips · https://developers.google.com/style/translation

## Attempto Controlled English (ACE) and PENG
- **ACE** (University of Zurich, since 1995):
  - Translates unambiguously into first-order logic (via Discourse Representation Structures) and into OWL.
  - Function words are fixed. Content words come from the user.
  - **Deterministic rules:**
    - A prepositional phrase attaches to the verb.
    - "a relative clause always modifies the immediately preceding noun phrase".
    - "and" binds tighter than "or".
    - A pronoun refers to the most recent, most specific noun phrase that agrees with it.
  - **Evidence:** 64 participants found ACE easier to understand than Manchester OWL syntax (a formal ontology notation), with less learning time and better acceptance (Kuhn 2013).
- **PENG** (Processable English, Schwitter 2002):
  - Builds on ACE and is unambiguous.
  - A "look-ahead" editor shows which word categories can come next. **Unverified:** this detail comes from an abstract.
- Sources: http://attempto.ifi.uzh.ch/site/docs/ace_nutshell.html · https://semantic-web-journal.net/node/167 · Kuhn 2014

## Caterpillar Technical English (CTE) and KANT
- **Predecessor, Caterpillar Fundamental English (1971):** 800–1,000 Basic English words with one meaning each. It aimed to remove the need for translation and was never enforced.
- **CTE** (from 1991, with the KANT machine-translation system from Carnegie Mellon):
  - About 70,000 narrow-meaning terms.
  - Limits on pronouns, conjunctions and subordinate clauses.
  - The ClearCheck checker enforces the rules.
  - Rewrites it requires: "When you start the engine", not "When starting…"; "pumps that are mounted", not "pumps mounted".
- **Evidence:**
  - Average parses per sentence fell **from 27.0 to 1.04**.
  - **95.6%** of sentences got a single meaning.
  - English-to-French machine translation reached **90%** accuracy.
- Sources: https://aclanthology.org/www.mt-archive.info/TMI-1995-Mitamura.pdf · Kuhn 2014

## Other subsets (from Kuhn 2014 unless noted)
- **IBM EasyEnglish:** a checker suggests changes and does not enforce them. A document's "clarity index" must pass a threshold.
- **Ericsson English:** a closed word list. A new word is allowed only with a definition written in Ericsson English.
- **Bull Global English:** "≤21 words" per sentence and "One thought per sentence".
- **GM Global English:** 15 rules under "be brief, be clear, be direct, be culturally alert". It bans the passive.
- **Kohl, *Global English Style Guide* (SAS 2008):** guidelines, not a controlled language. Keep optional syntactic cues, and make "no change that will sound unnatural to native speakers".
- **VOA Special English (since 1959):** about 1,500 words, read about one-third slower. Writers use "short sentences in the active voice that contain only one idea".
- **Simple English Wikipedia:** starts from the 850 Basic English words. At most one subordinate clause per sentence, and no contractions. Articles are often 25–50% *longer* than the English versions: "not shorter English".
- Sources: https://techscribe.co.uk/ta/global-english-style-guide.htm · https://afsa.org/sites/default/files/flipping_book/0104/35/ · https://simple.wikipedia.org/wiki/Wikipedia:How_to_write_Simple_English_pages

## Military brevity codes and BLUF
- **Multi-Service Brevity Codes (ATP 1-02.1):**
  - The current edition is April 2025 (per Wikipedia).
  - The 2005 edition is verified. It says brevity codes provide "no security"; their "sole purpose" is "the shortening of messages". All Services agree to the meanings.
  - Each term has one definition and a domain tag.
  - Opposites are explicit: TALLY is the "Opposite of NO JOY".
  - Thresholds have names: JOKER is a fuel state above BINGO.
  - Example: WINCHESTER = "No ordnance remaining".
- **BLUF ("bottom line up front," from the AR 25-50 Army writing standard):** put the main point first, and use active voice and short sentences and paragraphs. **Unverified** against the current text: "single, rapid reading" and a 15-word average.
- Sources: https://www.christianfighterpilot.com/articles/files/brevityjp.pdf (2005 edition) · https://en.wikipedia.org/wiki/Multi-service_tactical_brevity_code · https://armyintelligence.tpub.com/pd2203b/pd2203b0110.htm · https://en.wikipedia.org/wiki/BLUF_(communication)

## Rules worth borrowing for AI agents
1. **Bottom line first:** the first sentence states the result, the decision needed, or the request. (BLUF; ISO 24495 "relevant")
2. **Mark the speech act** with one of 8 markers: INFORMATION, ADVICE, WARNING, INSTRUCTION, QUESTION, ANSWER, REQUEST, INTENTION. Under ADVICE the reader decides. An INSTRUCTION binds and needs authority. (SMCP)
3. **INFORMATION holds only observed facts;** put inference under ADVICE. An ANSWER contains no new question. (SMCP)
4. **≤20 words per instruction sentence and ≤25 per descriptive sentence.** One instruction per sentence, in the imperative, with the condition first. (STE 5.1–5.3; GOV.UK; Google)
5. **One term, one meaning:** no synonyms for variety. Define a new term once, using approved words. (STE 1.3; SMCP; Microsoft; Ericsson English)
6. **≤5 sentences per paragraph** (GOV.UK; STE allows 6), and ≤3 joined clauses (Microsoft).
7. **≤3 topics per message.** Send a critical long item, such as a plan or a command list, as a message of its own. (FAA AM-09/2)
8. **Noun stacks of ≤3 nouns.** (STE 2.1; Google says 2)
9. **Active voice.** Use the passive only when the agent is unknown. Use simple tenses. (STE 3.2/3.6)
10. **Answer and acknowledge in full sentences:** "Yes, the tests pass", not "Yes". "I will deploy to staging", not "OK". (SMCP 4.1–4.5)
11. **Read back critical values** (paths, versions, amounts, destructive commands) before acting, and the sender checks the readback. "Received" (ROGER) is not "will comply" (WILCO). (ICAO/SERA.8015)
12. **Explicit states:** "Stand by" with a time, "No information", "Unable", and "Correction:" followed by the corrected part. (SMCP; SERA)
13. **Use *must* for requirements and *can* for options.** Never *shall*. (Federal guidelines; GOV.UK)
14. **Parser cues:** keep "that/who" and articles. No contractions, idioms, semicolons, or subjectless "-ing" clauses. Make each pronoun refer to the nearest noun. (Microsoft; Google; STE 8.1; KANT; ACE)
15. **Test by paraphrase or action,** not by asking "is this clear?" Simplified text can be longer, so measure outcomes, not word count. (Federal guidelines VBA example; Simple English Wikipedia; mixed STE evidence)
