# Agent-to-agent communication: existing standards

Research notes, 2026-12-07. "Verified" means I opened the source and read the passage. Some sites blocked automated fetches (403). For those I read a mirror or an abstract service, and I say which one I used.

## 1. Software agent protocols

### Google Agent2Agent (A2A)
- **Objects:** `Task` (`id`, `contextId`, `status`, `artifacts`, `history`, `metadata`). `TaskStatus` (`state`, `message`, `timestamp`). `Message` (`messageId` required, `role` user|agent, `parts` required, `contextId`, `taskId`, `referenceTaskIds`, `metadata`, `extensions`). `Artifact` (`artifactId` required and unique within the task, `name`, `description`, `parts` required with at least one, `metadata`). A `Part` holds exactly one of `text`, `raw`, `url` or `data`, plus an optional `mediaType`.
- **States** (current spec, written as `TASK_STATE_*`): submitted, working, input-required, auth-required, completed, failed, canceled, rejected, unspecified. **Terminal:** completed, failed, canceled, rejected. **Interrupted:** input-required, auth-required. Version 0.3.0 used kebab-case strings such as `"input-required"`, plus `"unknown"`.
- **Rules:** The agent generates the task id. The agent MUST reject a message whose `contextId` and `taskId` don't match. Clients SHOULD use `referenceTaskIds` to point to related tasks. Messages carry "instructions, context, questions, answers, or status updates". "artifacts are the actual deliverables."
- **Problem it solves:** a shared task lifecycle, so the client always knows whether the work is running, blocked on it, or finished.
- **Sources:** https://a2a-protocol.org/latest/specification/ · https://a2a-protocol.org/latest/topics/key-concepts/ · https://a2a-protocol.org/v0.3.0/specification/

### Model Context Protocol (MCP), tools
- **Fields:** A tool has `name`, `title`, `description`, `inputSchema` and an optional `outputSchema`. A result has `content` (text, image, audio, resource_link or embedded resource), an optional `structuredContent` and `isError`.
- **Rules:** If a tool declares an output schema, "Servers MUST provide structured results that conform to this schema" and clients SHOULD validate them. A tool that returns structured content "SHOULD also return the serialized JSON in a TextContent block". There are two error channels. Protocol errors are JSON-RPC errors for things like an unknown tool or invalid arguments. Tool execution errors are returned inside the result with `isError: true`, for API failures, invalid input data and business-logic errors, so the model sees them and can react.
- **Sources:** https://modelcontextprotocol.io/specification/2025-06-18/server/tools

### FIPA ACL (SC00061G, SC00037J, both "Standard", 2002-12-03)
- **Message parameters:** `performative`, `sender`, `receiver`, `reply-to`, `content`, `language`, `encoding`, `ontology`, `protocol`, `conversation-id`, `reply-with`, `in-reply-to`, `reply-by`. "the only parameter that is mandatory in all ACL messages is the performative". `reply-with` is for following a thread "where multiple dialogues occur simultaneously". `reply-by` is "the latest time by which the sending agent would like to receive a reply."
- **The 22 communicative acts:** accept-proposal, agree, cancel, cfp, confirm, disconfirm, failure, inform, inform-if, inform-ref, not-understood, propagate, propose, proxy, query-if, query-ref, refuse, reject-proposal, request, request-when, request-whenever, subscribe.
- **Key definitions:**
  - *agree*: "agreeing to perform some action, possibly in the future", with the conditions attached.
  - *refuse*: "refusing to perform a given action, and explaining the reason for the refusal".
  - *failure*: "an action was attempted but the attempt failed". The content is the action plus "a proposition giving the reason for the failure".
  - *inform*: the sender "holds that some proposition is true", a sincerity condition.
  - *not-understood*: the only act every compliant agent must implement.
- **Problem it solves:** separates the intent of a message (the performative) from its content. In particular, "won't do" (refuse), "tried and failed" (failure) and "will do" (agree) are distinct acts, and each must carry a reason.
- **Sources:** http://www.fipa.org/specs/fipa00061/SC00061G.html · http://www.fipa.org/specs/fipa00037/SC00037J.html. fipa.org returned 403, so I read the PDF copies of both specs hosted at ppgia.pucpr.br.

### KQML (DARPA Knowledge Sharing Effort, draft spec)
- **Parameters:** like FIPA's (`:sender`, `:reply-with`, `:in-reply-to`, `:content` …), plus `:force`, whether the sender may later deny the message.
- **Performatives:** over 40 reserved, for example tell, ask-one, achieve, `sorry` ("S cannot provide a more informative reply") and `error` ("S considers R's earlier message to be malformed").
- **Source:** https://research.cs.umbc.edu/kqml/papers/kqmlspec.pdf. Unverified: the date. My text extraction dropped the digits, and the draft is usually cited as June 1993.

### OpenAI Agents SDK handoffs
- **How it works:** A handoff is exposed to the model as a tool (`transfer_to_<agent_name>`). `input_type` is for "small model-generated metadata such as a reason or priority". By default the next agent "gets to see the entire previous conversation history", and `input_filter` can trim it.
- **Lesson:** the default handoff passes the whole conversation, not a brief.
- **Source:** https://openai.github.io/openai-agents-python/handoffs/

## 2. Practitioner and research writing on multi-agent failure

### Anthropic, "How we built our multi-agent research system"
- **Brief contents:** "Each subagent needs an objective, an output format, guidance on the tools and sources to use, and clear task boundaries."
- **Failure from vague briefs:** "research the semiconductor shortage" led one subagent to cover the 2021 crisis while "2 others duplicated work investigating current 2025 supply chains."
- **Effort scaling:** a simple fact needs "1 agent with 3-10 tool calls". Complex research uses "more than 10 subagents with clearly divided responsibilities".
- **Outputs by reference:** "Subagents call tools to store their work in external systems, then pass lightweight references back to the coordinator", which avoids a "game of telephone".
- **Cost:** about 15× the tokens of a chat. Multi-agent beat single-agent by 90.2% on their internal research eval.
- **Source:** https://www.anthropic.com/engineering/multi-agent-research-system

### Cognition (Walden Yan, 2025-06-12), "Don't Build Multi-Agents"
- **Principles:** (1) "Share context, and share full agent traces, not just individual messages". (2) "Actions carry implicit decisions, and conflicting decisions carry bad results."
- **Flappy Bird example:** one subagent built a Super Mario-style background, and another built a bird that didn't match it.
- **Recommendation:** a single-threaded linear agent. For long tasks, add a model that compresses history "into key details, events, and decisions".
- **Source:** https://cognition.com/blog/dont-build-multi-agents (cognition.ai redirects here)

### Cemri et al., "Why Do Multi-Agent LLM Systems Fail?" (MAST; arXiv 2503.13657, v3 Oct 2025, NeurIPS 2025 D&B)
- **Scope:** 1,600+ annotated traces from 7 frameworks. 14 failure modes in 3 categories. Inter-annotator agreement κ = 0.88.
- **Inter-agent misalignment (FC2):** "a breakdown in critical information flow from inter-agent interaction". Its modes: conversation reset 2.2%, fail to ask for clarification 6.8%, task derailment 7.4%, information withholding 0.85%, ignored other agent's input 1.9%, reasoning-action mismatch 13.2%. These sum to about 32% of failures. The sum is mine; the text gives only per-mode figures. Secondary sources quote 32.3%.
- **Other categories:** System design is about 44%: disobey task specification 11.8%, step repetition 15.7%, unaware of termination conditions 12.4%. Task verification is about 23.5%: premature termination 6.2%, no or incomplete verification 8.2%, incorrect verification 9.1%.
- **Interventions:** better role specifications gave +9.4% on ChatDev. A high-level objective-verification step gave +15.6%. The authors say "Solutions focused on context or communication protocols are often insufficient for FC2 failures."
- **Sources:** https://arxiv.org/abs/2503.13657 · https://arxiv.org/html/2503.13657v3

## 3. Human high-stakes formats

### SBAR (healthcare)
- **Fields:**
  - **S**ituation: "a concise statement of the problem".
  - **B**ackground: "pertinent and brief information".
  - **A**ssessment: "analysis and considerations of options — what you found/think".
  - **R**ecommendation: "action requested/recommended — what you want".
- **Origin:** Kaiser Permanente Colorado (IHI). The often-claimed navy-submarine origin is unverified.
- **Evidence:** a systematic review of 11 studies (8 before-after, 3 controlled trials) measured 26 outcomes, of which 8 improved significantly. It found "moderate evidence for improved patient safety", strongest for structuring telephone calls. PSNet calls the overall results "mixed".
- **Sources:** https://www.ihi.org/library/tools/sbar-tool-situation-background-assessment-recommendation · Müller et al., BMJ Open 2018;8:e022202 (abstract via Europe PMC, PMID 30139905) · https://psnet.ahrq.gov/primer/handoffs

### I-PASS (healthcare handoff)
- **Fields:**
  - **I**llness severity: "stable," "watcher," or "unstable".
  - **P**atient summary.
  - **A**ction list: to-dos for the receiver.
  - **S**ituation awareness and contingency plans: "often in an 'if—then' format".
  - **S**ynthesis by receiver: the receiver asks questions and confirms the plan.
- **Evidence:** Starmer et al., NEJM 2014;371:1803-12. Nine hospitals, 10,740 admissions. Medical errors fell from 24.5 to 18.8 per 100 admissions (−23%). Preventable adverse events fell from 4.7 to 3.3 (−30%). Oral handoff time per patient barely changed (2.4 vs 2.5 min).
- **Follow-up:** a 32-hospital study (J Hosp Med 2023;18:5-14) found fewer handoff-related adverse events. The −47% figure is from a search summary of the PMC paper, unverified.
- **Sources:** https://psnet.ahrq.gov/primer/handoffs · NEJM abstract via Europe PMC (PMID 25372088; nejm.org returned 403) · https://psnet.ahrq.gov/issue/implementation-i-pass-handoff-program-diverse-clinical-environments-multicenter-prospective

### Military orders and reports
- **Five-paragraph order:** "The five-paragraph format (situation, mission, execution, sustainment, and command and signal) is the standard for issuing Army orders." The Marine Corps form is SMEAC, with administration and logistics in place of sustainment (that detail is secondary, unverified).
- **Commander's intent:** "a clear and concise expression of the purpose of the operation and the desired military end state". It helps subordinates "act … without further orders, even when the operation does not unfold as planned". It may include purpose, key tasks and end-state conditions. "If it is longer than a brief paragraph it is probably too long."
- **Mission orders:** "emphasize to subordinates the results to be attained, not how they are to achieve them". Tasks include "who, what, when, where, and why" with "particular emphasis on the purpose (why)".
- **Disciplined initiative:** subordinates deviate only when the plan is "no longer suitable", act toward the intent, and report "the new situation when able".
- **BLUF** (Air Force *Tongue and Quill*, AFH 33-337, 2015): "state your position, main point or purpose up front, then go into the details". There is an exception for hostile audiences.
- **BLIND** (same handbook): **B**ottom **L**ine, **I**mpact, **N**ext steps, **D**etails.
- **Army regulation:** AR 25-50 also requires BLUF, but I could not open it (403). Its exact wording is unverified.
- **SITREP:** the line-by-line format is in FM 6-99, which I could not open. Unverified.
- **Sources:** https://irp.fas.org/doddir/army/adp6_0.pdf (ADP 6-0, 31 July 2019) · https://www.govinfo.gov/content/pkg/GOVPUB-D301-PURL-gpo67301/pdf/GOVPUB-D301-PURL-gpo67301.pdf

### Aviation readback and hearback, closed loop
- **NASA ASRS Directline #1 (1991):** pilots read back wrong numbers and controllers fail to catch them, which is "the hearback problem". "controller silence is not confirmation of a readback's correctness". "Don't read back a 'best guess'". "'Okays,' 'roger's,' and mike clicks are poor substitutes for readbacks."
- **FAA DOT/FAA/AM-09/2 (Prinzo, 2009):** analysed 51 hours of en-route communication. Longer messages produced more omissions and readback errors. Its recommendations:
  - "No more than three aviation topics" per transmission.
  - Give a route clearance as a stand-alone transmission.
  - Repeat or spell identifiers.
  - Don't use or accept slang.
  - Cut excess words.
- **Unverified:** the AIM 4-4-7 wording (faa.gov returned 403), and the oft-cited Cardosi figure that readback/hearback errors are 47% of reported errors (from a search snippet only).
- **Sources:** https://www.faasafety.gov/files/events/GL/GL05/2007/GL0515272/Readback___Hearback.pdf (copy of ASRS Directline) · https://libraryonline.erau.edu/online-full-text/faa-aviation-medicine-reports/AM09-02.pdf

### IMO Standard Marine Communication Phrases (Resolution A.918(22), adopted 29 Nov 2001)
- **Eight message markers**, each spoken before the message:
  - INSTRUCTION: binding, "by a Regulation". The recipient must follow it unless it has safety reasons, which it must report back.
  - ADVICE: "by a Recommendation". The decision stays with the recipient.
  - WARNING: danger.
  - INFORMATION: "restricted to observed facts".
  - QUESTION: the recipient "is expected to return an answer".
  - ANSWER: "an answer should not contain another question".
  - REQUEST: asks for something to be arranged or provided.
  - INTENTION: announces the sender's own immediate action.
- **Responses:**
  - "Yes/No" followed by the phrase in full.
  - "Stand by" followed by "the time interval within which the information will be available".
  - "No information."
  - To an instruction or advice: "I will/will not …" plus the instruction in full.
  - "Mistake … Correction …"
- **Design rules:** "avoiding synonyms", "avoiding contracted forms", "providing one phrase for one event".
- **Sources:** https://www.imo.org/en/OurWork/Safety/Pages/StandardMarineCommunicationPhrases.aspx · resolution text read via a mirror at https://lnx.scmncamogli.org/oldsite/frasi_inglesi.pdf

### Incident command (Google SRE, PagerDuty)
- **Google SRE:** "The incident commander's most important responsibility is to keep a living incident document." Handoff: the outgoing commander "should not leave the call until receiving firm acknowledgment of handoff".
- **SRE incident state document:** Summary (one line: impact and cause), Status (active/mitigated/resolved), Command Post, Command Hierarchy (current and next IC), Detailed Status (last updated, by whom), Exit Criteria [TODO/DONE], TODO list and bugs filed [TODO/DONE], Incident timeline (most recent first, UTC).
- **PagerDuty incident commander guide:**
  - Assigning work: "Assign the task to a specific person directly." "Time-box the task with a specific number of minutes."
  - Template: "A, please perform B, I'll come back to you in X minutes. Understood?"
  - "Never say 'Can someone...'" because of the bystander effect.
  - "Confirm that the responder has acknowledged and understood the instructions."
  - Status updates: "Here's a status update: …" Keep them "short and factual".
  - "Clear is better than concise."
- **Sources:** https://sre.google/sre-book/managing-incidents/ · https://sre.google/sre-book/incident-document/ · https://docs.pagerduty.com/ops-guides/incident-response-guide/incident-commander (response.pagerduty.com redirects here)

## Rules worth borrowing for agent-to-agent messages

1. **Use a fixed status vocabulary.** Allowed values: `working`, `input-required`, `completed`, `failed`, `rejected`, `canceled`. Keep "tried and failed" (`failed`, with the reason) separate from "won't do" (`rejected`, with the reason). Sources: A2A TaskState; FIPA failure and refuse.
2. **Give every message explicit ids.** Include the task id, the parent or context id, and the id of the message it answers. Never rely on "the above". Sources: A2A `taskId`/`contextId`/`referenceTaskIds`; FIPA `conversation-id`/`in-reply-to`.
3. **Put the bottom line first.** The first line is the result, decision or ask, then the details. Sources: BLUF and BLIND; the SRE summary line; I-PASS leads with severity.
4. **Every brief states goal, purpose, done-when, sources, bounds and output format.** Sources: Anthropic; ADP 6-0 intent, key tasks and end state; SRE exit criteria. Vague briefs caused duplicated work (Anthropic). Ignoring the task specification and the termination conditions accounts for about 24% of MAST failures.
5. **Pass on decisions already made, not just the task.** List the choices and assumptions the worker must respect. Sources: Cognition, "actions carry implicit decisions"; MAST withholding and derailment modes.
6. **Read back non-trivial tasks before starting.** The worker restates the goal and done-when in one line. Silence is not acceptance. Sources: I-PASS synthesis by receiver; ASRS hearback; PagerDuty "Understood?"; FIPA agree.
7. **Label each statement's type.** Keep fact, assessment, recommendation, question and intention apart. Mark guesses as guesses with a confidence. Sources: SBAR's S/B vs A vs R; SMCP INFORMATION is "restricted to observed facts"; FIPA's sincerity condition.
8. **State what is not done and why.** List open items as TODO/DONE. Report errors inside the result, where the reader sees them, not only in logs. Sources: SRE TODO/DONE; MCP `isError`; FIPA failure carries a reason; MAST premature termination (6.2%).
9. **Say how the result was verified.** If it wasn't, say "unverified". Sources: MAST task-verification failures (about 23%), and a verification step gave +15.6%.
10. **Ask instead of assuming.** When blocked, return `input-required` with one precise question. An answer contains no new question. If the information is not yet available, say "stand by until <time>". Sources: MAST FM-2.2 (6.8%); SMCP 4.3 and ANSWER; A2A input-required.
11. **Give deliverables by reference.** Write the artifact to a path or id and reference it; don't paraphrase long output into the message. Sources: Anthropic's "lightweight references"; A2A artifacts vs messages; MCP `structuredContent`.
12. **Keep messages small and consistent.** At most about three topics per message. Spell out identifiers exactly. One term per concept, no synonyms, no slang. Give contingencies as if-then. Sources: FAA AM-09/2; SMCP "one phrase for one event"; I-PASS contingency plans.

### (a) Task brief, lead to worker (minimal template)

```
TASK <task-id>  context: <parent-id>  to: <worker>  reply-by: <time or budget>
GOAL: <one sentence: the result wanted>
WHY: <purpose; what the lead will do with the result>
DONE WHEN: <checkable end state>
KNOWN: <facts and decisions already made, with ids/paths; "none">
SOURCES/TOOLS: <what to use; what not to use>
BOUNDS: <in scope / out of scope / must not / budget>
OUTPUT: <format, and where to write the artifact>
IF: <if X then Y>; if blocked -> status input-required with one question
CONFIRM: restate GOAL + DONE WHEN in one line before starting (non-trivial tasks)
```

### (b) Report, worker to lead (minimal template)

```
REPORT <task-id>  re: <message-id>  status: completed|input-required|failed|rejected|working
BOTTOM LINE: <result or ask, 1-2 sentences>
DONE: <what was done; verified how / "unverified">
NOT DONE: <what remains and why; "none">
FACTS: <observed, each with source/id>
ASSESSMENT: <inferences, each marked likely/unsure>
DECISIONS MADE: <choices the lead did not specify; "none">
NEEDS: <one question per line; "none">
ARTIFACTS: <paths/ids>
NEXT: <recommendation; if working: next update by <time>>
```
