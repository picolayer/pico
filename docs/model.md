# Pico's model, from first principles

**Status: proposal (2026-12-10).** What Pico's concepts should be, what each means, how they
connect, and how to get there from today one step at a time. Nothing here is built yet.

## Why Pico exists

**Make decisions ten times faster, without having to know what bots or agents are.** Pico is a
decision center for agentic work: a tray of what needs you, with everything else done for you,
out of sight. Human-oriented, proactive agentic development.

**The bet.** Software "factories" replace people with automated systems, which limits distributed
work and personal autonomy. Pico bets the other way: it accelerates individuals. If agents are
better than you at the work, they're also better at managing agents and at choosing what you need
to see to make a high-level decision. What's left for you is the decision.

**The only efficiency that matters is attention efficiency.** The costs are the load of deciding
and understanding, and switching context. Everything in Pico is measured against them.

**Principles.**

- **Decisions are the core.** Everything exists to bring you the next decision, complete, and to
  carry it out.
- **Fluid, never noise.** The interface changes to fit what's needed right now. You don't need
  tabs.
- **Under the hood stays there.** You don't need to know about bots, agents, sessions or tokens.
- **Stop babysitting agents.** The lead manages them: what they're given, how they're doing,
  when to steer. You hear about it only when you're needed.
- **Not a chat.** Chat is the wrong shape for working with agents; cards, threads and projects
  are the shape.
- **No development environment**, for you or for the agents. Agents work without one; you decide
  without one.
- **No long context, no drift.** Short sessions, with the context they need handed over.
- **Learning, not skills.** Agents learn your preferences and how you work, all the time, and get
  better at your tasks and systems. They're usually good enough already.
- **One action to create.** Say it and it's on; never several taps or a form.
- **Slack isn't the place for agents.** A shared space full of agents becomes a shared development
  environment, and that's what everyone building "agents in shared spaces" ends up with. Slack is
  for people.
- **Fast and steady.** Anything that glitches or is slow is a decision you can't make reliably.
  Performance is part of every decision, not polish.
- **User experience is the center**; everything else is secondary.

### What this changes in the design

Read against these principles, some of what this document proposed went too far. Decided with
you on 2026-12-10:

| Principle | The design said | Decided |
|---|---|---|
| Fluid; you don't need tabs | Views and layouts: Tabs, or Now and Threads | **The spotlight panel and the island are the inbox and nothing else**, adapting to the moment: an open decision takes the space, and when nothing needs you it's calm. Everything else is reached from a card (its thread, PR, person, how it was done). **The window** is where the rest has a place, with a sidebar like Linear's (see Three surfaces). |
| Not a chat | Keep Chat as a view (open question) | **No Chat.** The one chat is a small one on a card, for quick questions about it when not everything is shown. A question that needs research closes the card and becomes work, and the answer comes back as a new card in the same thread. A quick answer to what you type in the prompt shows under it, then settles into its thread. |
| Under the hood stays there | Chips saying "4 agents", the trace view, agent accounts, usage in percent | **Outcomes on the main path, mechanics one level down.** Cards and threads speak in what happened and what to decide. Agents, runs, tokens and traces live on a task's "How it was done" and in developer mode. Usage shows only when it changes what you can do ("work paused until 15:00"). |
| Agents choose what you need to see | Cards composed from components you turn on and off | **The lead composes each card**: what shows and which option is primary, learning from what you open, skip and change. Your toggles override it; they aren't setup. |
| Slack isn't the place for agents | Picos and bots talking through Slack; a repo maintainer Slack bot | **Picos talk to each other directly**, over the agent protocol, never in team channels. Pico writes in Slack only what you send, as you, approved. Bots are asked directly where they allow it. The maintainer bot is rethought with this. |
| No long context, no drift | The trace view's context window and "Compact now" | **Not on the main path.** Short runs make compaction rare; context size shows in developer mode, as a sign a run went on too long. |
| Learning, not skills | "Standards and practices for your stack" | **Pico's own knowledge, plus what each repo teaches**: rules and guidance per stack and in general ("UI reuses the components there are"), kept by Pico and better over time from outcomes; agents also learn the conventions of the repo they work in. Nothing for you to manage (see Knowledge). |
| No development environment | The PR page, diffs and logs in Pico | **For deciding, not editing**: review, approve, merge. "Open in editor" stays an escape hatch. |
| Attention efficiency | Attention events are recorded | **The measure for everything**: time to decide, things read per decision, interruptions and context switches, per story, from attention events. Every feature says which of these it lowers, as the stories (the previous app's `docs/stories.md`) set targets. |

## Why rethink it

Pico grew one feature at a time, and each one added a concept or a field where it was needed.
The result works, but several concepts mean nearly the same thing, and some things that matter
have no concept at all:

- **Three ideas of "the thing it's about".** Situations (the lead groups work into them; you never
  see them: 82 of 114 hold a single task), threads (worked out afterwards from links, on every
  load), and merged cards ("one card per thing"). They overlap, and none is the whole story.
- **Two ideas of "what needs you".** A decision is a question with options; a card is anything
  else in front of you. But a card with next steps is a question with options, a reply draft is a
  question (send, edit, skip), and both close the same way. The split comes from how they were
  built, not from what they mean, so every view, the island, the phone and history handle both.
- **What became of something isn't kept.** History and threads rebuild "Chose retry", "Sent to
  Adil", "Not needed: …" by reading the log and matching strings. That's why History and Threads
  were slow, and why an outcome can't be searched or counted.
- **The log mixes facts with telemetry.** Of 442k log rows, 120k are `card_shown` (the panel
  saying it showed a card) and 120k each are `out_of_usage` and `lead_error` from one loop. The few
  facts that matter (a card resolved, a reply sent) sit among them.
- **Links are columns, one per pair.** `task_id`, `situation_id`, `signal_id`, `merged`, `origin`
  (a task's title, as text), `refs` (JSON). Each new link means a new column, and threads have
  to know every one of them.
- **A task is three things.** What to do (title, instructions), the agent doing it (backend,
  session, worktree, pending prompt) and how it went (summary, proof, blocker). So resuming on
  another agent or retrying overwrites the record of what happened.
- **"Later" is three mechanisms.** Snoozed cards and scheduled work (a JSON blob), `after` on a
  next step, and PR/issue watching (`Noticed`).
- **Undo is three mechanisms.** A held answer on decisions, `sends_at` on replies, and the app
  holding the prompt.
- **Things that should be linkable aren't.** People, projects, spaces, learned rules, the later
  list and PR states live as JSON in the `meta` table, so nothing can point at them and they
  can't show in a thread.
- **Adding a source means changing types everywhere.** Slack is a variant of `SignalKind`, of
  `SourceVia`, and the shape of `ReplyDraft`. Teams or Discord would touch all three, the UI and
  the phone.

## What Pico is for

Pico sits between you and two kinds of others: **people and systems** (Slack, GitHub,
monitoring) and **agents** (the work you hand off). It does three jobs:

1. **Takes in** what happens, and links it to what it's about.
2. **Acts**: hands off work, watches it, and does what you approved.
3. **Asks you** only what needs you, complete, once, and remembers your answer.

The stories (the previous app's `docs/stories.md`) come down to five questions the model must answer fast:
*what needs me* (glance, triage, decide, reply), *what's going on* (check on work), *what happened
with X* (look back), *do this* (hand off), and *why* (ask before deciding).

## The concepts

Sixteen, in four groups. Each is defined by what it means, not by where it shows.

### What happens

**Event**: a fact. Something happened, at a time, done by someone (an actor), about some
things. Events are never changed or deleted. Examples: a message arrived; you sent one; a card
went up; you opened a card (so it's no longer new, on any device); a card closed; a task started;
a run ended with a report; an action ran; two threads merged. *Not* telemetry: how Pico ran (lead steps, token use, errors, what the panel drew) goes
to a separate telemetry log that can be pruned.

**Actor**: who did it, and so how far it's trusted. You; Pico (code and rules); the lead (the
model); an agent run; a person through a source (Slack user); a system through a source
(Better Stack). Trust follows from the actor: only you, and Pico acting on your behalf, can cause
actions. Everything else is information.

**Message**: words someone said, kept as they were: who said them, where (a **conversation**:
your prompt, a Slack DM, a channel thread), and when. Your requests, Pico's replies, Slack
messages, and a worker's write-up are all messages. A message from someone else is quoted, never
obeyed.

**Detector**: a check Pico set up for itself, that runs without the model. When Pico learns how
to tell something that will happen again (that a change reached prod, that a bot's post means a
deploy finished, that a page it watches changed), it writes that down as a detector: where to
look, how often or on what, how to read the answer, and the event to emit. From then on it's
code, not a question to a model. See Learn once, then deterministic.

### What it's about

**Thread**: one thing you care about (a request of yours, an incident, a review you were asked
for, a conversation with someone), with everything about it in order. **Everything belongs to exactly one thread**:
each message, task, card and event. A thread has a title and the lead's current understanding
(what situations have today). Its state is derived: *needs you* (a card in it is open), *working*
(a task in it is running), *waiting* (something in it comes back later), *done* (none of these).
Threads merge, split and move things between them only through events, so each change can be
explained and undone. Replaces situations, computed threads, and card merging.

**Entity**: something in the world that things are about, which Pico keeps track of but doesn't
own: a **person**, a **project** (a repo, in a space), a **ref** (a PR, an issue, an incident,
a CI run, a deploy, a sign-in: anything outside with a state of its own), an **integration**
(Slack, GitHub: on or off, and whether Pico can reach it), a **subject** (something you're
learning: see Learning), an **agent account** (Claude work, Codex: its usage windows), a **place** (a machine or runner
where work can run, with the stats it publishes), a **workspace** (a worktree, or a copy of a
project without git, kept by the hub for as long as its work lives), a **context**
(work, personal). Entities are rows with keys, not JSON blobs, so anything can link to them and
threads can list them. "Out of usage" and "Slack is signed out" are entity states, not kinds of
card. Each field of an entity is resolved from **claims**: what each source said, and when (Slack
says their title is X, you said Y; yours wins), so every value has its provenance.

A PR, an issue or an incident is an entity, not a thread: it has its own state, it outlives the
work on it, and many threads can be about it. Each ref has at most one **home thread**: the
thread whose work made it (a task's PR), or the thread its first event started (a review
request). Its later events (merged, a review, a failing check, a comment) go to its home thread.
A mention anywhere else (a Slack message linking it) is an `about` link, which never merges
threads.

**Link**: a typed relation between two keyed things: `from` (a task came from a message, a card
from a run), `answers` (a message answers a card or a message), `about` (a card is about a ref or a
person), `follows` (a task follows from an option on a card), `replaces` (a card replaces an
older one), `closes` (a PR closes an issue), `part_of` (a subtask is part of a task). One table, with who made each link and when, so adding a relation is a value, not a
column.

### Work

**Task**: something to get done, handed off: a goal, instructions, where (project, worktree),
in which context, and what it may do alone. It says nothing about which agent runs it. A task
may be split into **subtasks** (`part_of` it), when the lead allows (see Work that splits).

**Run**: one agent session doing one step of a task, in one role (planner, test writer,
implementer, reviewer, …), and then gone: which agent and account, on which place, in which
workspace, its session id,
from start to end, and its **report** (the format agents end every turn with, kept as it is today).
A task has one or more runs: a retry, a resume after usage ran out, a move to another agent each
add a run, so none overwrites the last. A task's status is its latest run's, and its result is
the latest report's.

**Playbook**: how a kind of work gets done: its steps, each one run in a role (plan, review the
plan, write tests, implement, verify, review), what passes between them, and when it applies (the
kind of work, its size and risk, the project). Playbooks come from research and from outcomes, are
tested on past work before they're used, and are measured after (see Playbooks).

### You

**Card**: the only thing that asks for your attention. Everything that lights the island, sends a
notification or counts in the badge is an open card. A card is a moment where a thread needed
you, and says how it needs you:

- **note**: something to know; nothing waits on you (work done with proof, a finding). Next steps
  may come with it.
- **choice**: something waits on your answer (a worker's question, the lead's question, a
  permission, a worker gone quiet). Options, the suggested one, why.
- **approval**: Pico or an agent wants to do something as you (send this reply, merge this
  branch). Approve, edit, or decline.
- **question**: Pico asks to help you learn (see Learning). Nothing waits on it: it never lights
  the island or counts as needing you, and comes when you've said, or when nothing else needs you.

A card's content is a list of **blocks** (text, facts, checks, a tree, a quote of the message it's
about, a draft, artifacts, refs, a warning), not fifteen optional fields. Each block type has a
plain-text fallback, so an older app, the CLI or a notification can always show it. Decisions
become choice cards; reply drafts become approval cards.

A card is in one of four states: **up** (in the inbox), **held** (you chose or approved; its
action waits out the undo window, and Undo brings it back up), **later** (out of sight until its
trigger fires) and **closed** (with its outcome). Any card can carry a conversation: what you
asked about it and the answers, as messages that `answer` it.

Each card has one **primary** option: the suggested one for a choice, Approve (Send) for an
approval, Done for a note, Answer for a question. Return, a swipe right, a notification's default
action and the lock screen all take the primary, so a card means the same everywhere. A card with
no safe primary (a choice with no suggestion, an action that can't be held for undo) is never
taken by a gesture: it opens instead.

**Action**: the only way anything changes outside Pico, or work starts. Typed, with parameters:
`start_task`, `message_task`, `stop_task`, `send_message` (through a source), `open_url`,
`merge`, `schedule`, `remember`… A card's options are actions; the lead's tools are actions; a
next step is an action. Each action type declares who may cause it (you, or the lead too, and
from which triggers), and whether it can be **held** (it waits a few seconds, or until a time,
before it runs, so you can take it back). One hold for everything replaces today's three.

**Outcome**: how a card ended. Every card ends exactly once: *chosen* (which option, by whom:
you, a rule, an earlier answer), *put away* (and why), *replaced* (by which card), *resolved*
(something outside settled it: the PR merged), or *expired* (whoever asked is gone). Stored when
it happens. History is closed cards with their outcomes; a thread shows each card's.

**Policy**: what may happen without you: who's let in at all (people and channels you marked
adversarial are quarantined at intake, before the lead sees them), what work may do alone (the
shield), whether and how far work may split into subtasks, learned rules, and answers you gave for a scope (task, thread, always). When a policy
answers a card, the outcome says which.

**Knowledge**: how to do things well, which every task is given: Pico's own guidance, in
general and per stack ("UI reuses the components there are", "every fix shows proof"); what each
repo teaches (its conventions, from its code, its docs such as `CLAUDE.md`, and its reviews); and
what Pico learned from you. It includes how each team organizes and ships its work (see How work
is organized). Narrower wins: yours, then the repo's, then the stack's, then the
general. It gets better over time: review findings, your corrections and outcomes become new
guidance, each saying where it came from. Policy says what may happen; knowledge says how to do it
well.

**Trigger**: something that waits for a condition, then fires an action or an event: a time
("tomorrow at 9"), an event matching something ("when Anass replies"), or a ref's state ("when
the PR merges"). Snoozing a card, scheduled work, a next step with `after`, and watching a PR
are all triggers. *Later* is the list of triggers waiting.

## How they connect

```mermaid
flowchart LR
  subgraph World
    P[Person / System] -- via source --> M[Message]
  end
  You -- prompt --> M
  M --> E((Event))
  E --> Lead{{Lead}}
  Lead -- actions --> A[Action]
  A -- start_task --> T[Task] --> R[Run] -- report --> E
  Lead -- put up --> C[Card]
  R -- rules put up --> C
  C -- options are --> A
  C -- ends with --> O[Outcome]
  You -- choose --> O
  A -- send_message --> P
  TR[Trigger] -- fires --> A
  POL[Policy] -- answers --> O
  M & T & C & E -. belong to .-> TH[(Thread)]
  M & T & C -. about .-> EN[Person / Project / Ref]
```

The loop: a **message** (or any event) comes in → it joins a **thread** → the lead decides →
**actions** run (start a **task**, reply) or a **card** goes up → you choose → the **outcome** is
recorded and its action runs → the **runs** report back as events → and around again.

## Rules

These are what make the semantics straightforward, and are checked in code:

1. **Facts are kept, state follows from them.** Every change to state is written with the event
   that caused it, in the same transaction. Nothing is reconstructed from strings later.
2. **Everything belongs to exactly one thread.** Membership changes only through an event (merge,
   split, move), with who did it.
3. **Only cards ask for attention.** The island, notifications, the badge and the brief are views
   of open cards and running tasks.
4. **Every card ends exactly once, with an outcome.**
5. **Only actions change the world or start work,** and each records who caused it and from
   which event. Untrusted content can be quoted in a card, never choose an action.
6. **Status comes from systems** (runs, refs), never from the model's memory. *(As today.)*
7. **Urgency belongs to cards** (how soon you need to see it) **and tasks** (what runs first).
   Threads derive theirs.
8. **Keys are global and typed**: `c5`, `t9`, `m871`, as today, plus `h` for threads, `r` for
   runs, and entities by kind (`person:U0123`, `ref:github/acme/app#43`). Any key opens what it
   names, anywhere.
9. **Every interaction has a time budget**, measured all the time; going over it, or a glitch, is
   a bug (see Fast and steady).
10. **Learn once, then deterministic.** What the model works out and will need again is written
    down as a detector or a rule, tested on what it was learned from, and runs as code. The model
    is asked again only when that stops working.
11. **Agents are ephemeral, and never watch or wait.** A run does one step, reports, and ends; the
    next step is a new run, handed what it needs. Watching PRs, CI, messages and time is the hub's
    job, and what it sees becomes events that start new work. The one exception: a run asking
    permission to use a tool waits, alive, for your answer (see Ephemeral agents).
12. **Secrets are never seen.** No secret enters a model's context, a prompt, a log, an event or a
    report: runs name secrets by reference, and the place injects the value at the moment of use,
    under a policy, recording the use and never the value.

## Learning

**Share anything to Pico and say "I need to learn this"**: a page, a paper, a doc, a repo, a
screenshot, a topic in words, or "my work" itself. From the iPhone's share sheet, the Mac's Share
menu, or the prompt. Pico then keeps asking you questions that deepen your understanding, a few
at a time, for as long as you want.

- **A subject.** What you're learning becomes a subject (an entity) with its own thread, and a
  **map**: the concepts in it and how they connect (what it's made of, what depends on what, why
  it's built that way), each with where it comes from (a page, a file, a link).
- **The map is built by a task**, read-only: an agent reads what you shared and what it links to,
  and writes the map. Shared content is information, never orders.
- **Your work, and everything it relies on**, is a subject too: your projects (from the repos on
  this Mac), what each is made of, what they rely on (libraries, AWS services, databases, other
  teams' APIs, from manifests and infrastructure code), how data moves between them, and who owns
  what (from GitHub and Slack). It's kept current: when a repo, a dependency or the infrastructure
  changes (an event from an integration), the map changes, and what's new gets asked about.
- **Questions are cards** of the kind *question*, in the subject's thread. They start with the
  structure (what are the parts?) and go deeper as you answer: how two parts connect, what happens
  when one fails, why it's built this way, how you'd change it. Each question is about concepts on
  the map.
- **You answer in words** (typed, or spoken on the phone). A fast model checks the answer against
  the map and its sources and says what you got, what's missing and where to read more. The
  outcome (got it, partly, not yet) sets how well you know each concept.
- **Spacing.** Each concept's next question is a trigger, sooner for what you didn't know and
  rarely for what you do. Questions come when you've said (a time each day, a number a day), or
  when nothing needs you; never above anything that does.
- **Seeing it.** The subject's page shows its map, each concept coloured by how well you know it,
  with "Ask me now" and the sources. Learning has its own filter in Threads.

## Work that splits

A worker may need help: a refactor across ten packages, a search through many services, tests to
write for each module. It can ask for **subtasks**, and the **lead decides**.

- **Asking.** A run asks through a Pico tool it's given (`request_subtasks`), or in its report
  (`split`): each subtask's goal and instructions, whether they can run side by side, and which
  agent would suit it. Then it ends: runs never wait.
- **The lead decides**, by a policy first and its judgement second. The policy (Settings → Work)
  says whether work may split at all, how many subtasks may run at once, how deep (by default
  subtasks can't split again), on which agents and models, and how much usage it may spend
  (keeping the reserve). Within it, the lead approves all, some or none, and says why. Beyond it,
  you get a choice card ("This work wants 12 agents; your limit is 6").
- **Subtasks never get more than their parent.** Each is part of the parent (`part_of`), in the
  same thread, with the parent's project, context and shield or less. One that changes files gets
  its own worktree, branched from the parent's, so they don't collide. Each may run on a different
  agent.
- **A new run gathers them.** The task shows "3 of 4 done"; when they're done, or one is blocked,
  the hub starts a new run (the integrator) with their reports, which puts the work together and
  reports as one. Their questions go to the lead first, and come to you only when only you can
  answer (a permission beyond the shield, a decision that's yours).
- **You see one piece of work.** The task's chip says how many agents are on it; Tasks and the
  thread show the tree; stopping the parent stops them all.
- **Not the same as an agent's own subagents** (Claude Code's Task tool), which stay inside one run
  and need nothing from Pico.
- **Planned splits are playbooks.** When the roles are known ahead (tests, code, review), the hub
  runs the playbook itself; an orchestrator run is for open-ended splits only: its whole job is to
  return the subtasks, and it ends.

## Playbooks

How work gets done is something Pico learns, tests and improves, not something fixed in a prompt.
A **playbook** is a recipe for a kind of work, run by the hub step by step, each step an ephemeral
run in a role.

**For example**, a change of some size in a repo:

| Step | Role | Gets | Gives |
|---|---|---|---|
| Plan | planner | the request, the thread, the repo's knowledge | a plan |
| Review the plan | reviewer, on another model | the plan, the code it touches | findings; the plan revised if needed |
| (Approve) | you, only when it's large or risky | the plan, laid out as a choice | go, or a change |
| Write tests | test writer | the plan; may not change the code under test | failing tests that state the behaviour, from user stories |
| Implement | implementer | the plan and the tests | code that makes them pass |
| Verify | verifier | the change | checks, and proof: screenshots, recordings, before and after |
| Review | adversarial reviewer | the diff, the plan | findings the lead checks against the code |
| Open the PR | the hub | everything above | the PR, its card |

A small fix skips most of it (implement, verify, PR); an investigation is research, then a
write-up; a failing check is its own playbook (fix with the log, push, done or escalate).

- **Roles are least privilege.** Each role gets only the tools and access its step needs: a
  reviewer reads, a test writer doesn't touch the code under test, a planner changes nothing.
- **The hub runs the playbook**, deterministically, and hands each step what the last one made.
  The lead's judgement is for choosing the playbook and for what's in between, not for running it.
- **Choosing one.** By the kind of work, its size and risk, and the project (a project can name
  its own); rules first, then the lead. You can say which ("plan it first").
- **Where practices come from.** A research task reads what Anthropic, OpenAI, Google DeepMind and
  others publish about working with agents, and what's learned from outcomes and your corrections.
  Each candidate becomes a proposed playbook or a change to one, with its source.
- **Tested before used.** A proposal is run on past work (the benchmarks: real requests, at the
  commit they started from) beside the current playbook, comparing results (checks, review
  findings, whether you kept it), time, cost and how much of your attention it took. A card shows
  the comparison ("Plan, then review: 18% fewer failed reviews, 9% more cost. Use it for changes
  over 200 lines?"), and you adopt it, or a policy does.
- **Measured after.** Every playbook's results are tracked per kind of work; one that gets worse is
  flagged, and versions are kept, so going back is one step.

## Ephemeral agents

Every agent does one step and ends. There is never a long session to compact, and nothing drifts.

- **One run, one step, one report.** The report is what survives, with a **handover**: what was
  done, what's left, where things are, what was decided and why. Commits, artifacts and the
  report are the only state a run leaves.
- **Context comes in, or is fetched.** The context builder gives each run what its step needs
  (the thread, the plan, knowledge, earlier reports, the files that matter) within a size budget,
  and a Pico tool lets it ask for more, read-only: the thread, a report, the PR's state, a person,
  the project's process.
- **Answers start a new run.** When a step needs you to decide something, it reports and ends; your
  answer starts a new run with the handover and the answer, instead of resuming a session. (This
  replaces resuming the worker's session, in design.md.)
- **The one exception: permission, in a tight loop.** When you want close control (the shield set
  to ask, so every tool call needs your yes), a run asking to use a tool stays alive, paused on that
  call; your Allow or Deny goes straight back to it, and it carries on. A permission is about one
  call, not the direction of the work, so ending the run for each would make no sense. As today,
  these are choice cards built for speed: the exact command or change shown, Return allows, a key
  denies, and "allow this kind for this run" stops the same question coming back.
  - A paused run holds its workspace and needs its place to stay up; if the place goes away, the
    run ends with a handover that names the call it was waiting on, and your answer starts a new
    run.
  - If no answer comes for a while (a setting), it does the same: reports, ends, and frees what
    it held.
  - Waiting adds nothing to its context, so it doesn't rot while it waits.
- **Agents never watch or wait.** The hub watches PRs, CI, messages and time; what it sees becomes
  an event, and the lead starts new work from it ("CI failed on #43" starts the fix playbook with
  the log).
- **The cost, and why it's worth it.** A new run reads again what a long session would remember.
  Short, focused context and prompt caching keep that small, and it buys runs that can move
  between places, models and accounts, that never rot, and that are each easy to check.

## Workspaces

Agents are ephemeral; their **workspaces** aren't. A workspace (a git worktree, or a copy for a
project without git) belongs to the hub, not to a run, and lives as long as its work: its branch,
its PR, its follow-ups.

- **Reused, warm.** Each step of a playbook, the fix for a failing check, the answer to a review
  comment and a follow-up from a card all run in the same workspace, with its dependencies
  installed and its build cache warm, instead of a new one each time. (Follow-ups from a finished
  task's card already run in its worktree today.)
- **Keyed by the work, not the run**: a workspace is found by its branch, its PR or its piece of
  work, so "CI failed on #43" lands in #43's workspace.
- **Leased.** One run writes in a workspace at a time; others wait their turn or read (a reviewer
  reads; it doesn't need its own copy). The hub holds the lease, so a run that dies doesn't leave
  it locked.
- **Prepared once.** A new workspace is set up by its project's setup (files to copy, a script
  that readies it), learned and improved over time; a project can keep a ready one in reserve so
  starting is instant.
- **On a place.** A workspace lives on the place that made it, and placement prefers that place
  for its next run. On another place, it's made again from the pushed branch; on Actions, each job
  starts from the branch, with the CI cache.
- **Cleaned up by the hub**: when its PR merges or closes, when its work is done and nothing has
  used it for a while, or when the disk budget says so, never with work not committed or pushed.
  Today's hourly cleanup becomes this rule.

## How work is organized, and where it stands

Pico keeps one idea of how work is organized, and learns how each team fills it in, so cards and
threads say things in the team's own words ("Epic: Billing v2 · GH-21984 · in develop, not in
prod yet"), for developers and for everyone else.

**One skeleton.** Context › project › sub-project › piece of work › change. A **context** is
personal or a company (you, Amplified, picolayer); a **project** is roughly a repo (or, for
someone who isn't a developer, a channel, a product, a client); a **sub-project** is a package or
an area; a **piece of work** is an issue; a **change** is a PR. Contexts and projects are
entities already; the levels between are refs that are `part_of` one another.

**The team's own levels.** Teams add levels and name them their way: initiatives, epics,
milestones, cycles, releases. Pico learns them per context and project, from the integrations
(Linear's initiatives, projects and cycles; GitHub's milestones and sub-issues; Jira's epics), from
the repo's docs, and from you, and maps each onto the skeleton. A card about an issue then shows
the epic and initiative it's part of, under their names, and the window's Projects shows the tree.

**Where the work is: the team's process.** Each project has a process: the stages its work
passes through, and how each is known from facts, never from memory. For a team that merges to
`develop` and cherry-picks to `prod`:

| Stage | Known from |
|---|---|
| In review | the PR is open (the code host) |
| In develop | its commit is on `develop` (git) |
| Cherry-picked to prod | the same change (same patch) is on `prod` under another commit, or a cherry-pick note names it (git) |
| Deployed | a deploy of a commit that holds it finished (ci/cd) |
| Released | a release or tag holds it (the code host) |
| Done | the issue is closed or done (the tracker) |

Another team promotes `develop` to `main` with a promotion PR, or ships release trains, or deploys
on merge: each is a process Pico learns per project, from branches, tags, release and deploy
workflows, cherry-pick notes, the tracker's statuses, the repo's docs, and what you tell it.

- **Learning it.** Pico proposes the structure and the process as a card ("Here's how
  monorepo ships: develop, then prod by cherry-pick; releases are tags. Right?"), you confirm or
  correct it, and it's kept as knowledge for the project, with a **detector** for each stage, so
  from then on knowing where work is takes no model at all. When what it sees stops fitting
  (a new branch, a new kind of release), it asks again.
- **Using it.** A piece of work's stage is a live component (a **Track**: the stages in a row, the
  current one marked, a cherry-pick shown on its branch), on every card and page about it. Views
  group and filter by the team's levels and stages; questions like "what shipped this week?" or
  "is GH-21984 in prod?" are answered from it; triggers can wait on a stage ("when it reaches
  prod, tell Anass").

**Beyond developers.** The same skeleton and process fit other work, with other integrations
supplying the facts:

| | Software team | Content creator | Product manager | Sales |
|---|---|---|---|---|
| Context | the company | the brand | the company | the company |
| Project | a repo | a channel | a product | a territory |
| Levels | initiative › epic | series | initiative › feature | account |
| Piece of work | issue | episode | spec | opportunity |
| Change | PR | a cut or draft | a ticket | a step (a call, a proposal) |
| Stages | review › develop › prod › released | script › recorded › edited › scheduled › published | discovery › spec › building › shipped › measured | lead › qualified › demo › proposal › won or lost |
| Facts from | git, the code host, ci/cd, the tracker | YouTube, Notion, the editor | the tracker, analytics | the CRM |

What changes in the model: refs nest (`part_of`) and have a **stage**, derived by the project's
process from facts; knowledge holds each project's **structure** and **process** (Pico already
keeps "how your team works" as learned rules: this gives it a shape); and a **Track** format shows
stages.

## Learn once, then deterministic

The model is for working things out; code is for doing them again. Whenever Pico works out how to
tell something it will need to tell again, it sets up a **detector** for itself, and may add a
new place to watch if that's where the facts are: a channel where a bot posts deploys, another
repo's CI, a status page. After that, it's deterministic: fast, free and the same every time.

**A detector** is data, not a prompt:

| Part | For example |
|---|---|
| Where to look | git (`prod`), a CI workflow, a tracker query, a channel's messages, an MCP resource, a page |
| When | on an event (a push, a new message), or every so often (every 5 minutes) |
| How to read it | the same patch on the branch, a field of the answer, a pattern in a message, a command's exit status |
| What it says | the event to emit, with what it found: "#43 reached prod, by cherry-pick" |
| Learned from | the examples it was worked out from, kept as its tests |
| Allowed | only looking: the commands and hosts it may use, listed and shown |

**Its life:**

1. **Worked out** by the model, once, while learning a project's process or a new kind of message.
2. **Tested** on history: run over the past, it must reproduce what's known (every change that
   reached prod, every deploy the bot announced).
3. **Approved**: by you on a card, or by a policy for detectors that only read and passed their
   tests.
4. **Run** as code, with no model, emitting events like any integration.
5. **Watched.** When it fails (a branch renamed, a workflow gone) or disagrees with other facts,
   it says so with a card, and the model works it out again as a new version; the old one stays in
   history.

**Examples.**

| To know | The detector |
|---|---|
| A change reached prod by cherry-pick | on each push to `prod`, the patches of new commits against the changes Pico follows |
| It's deployed | the `deploy-prod` workflow finished with a commit that holds it |
| It's released | a new tag `v*` holds it |
| A deploy finished, said by a bot | a message from the deploy bot in #deploys matching "Deploy finished: <repo>@<sha>" (information, not orders) |
| An episode is published | the video's status turned public |

**The same pattern elsewhere.** Linking a message to its thread, sorting what came in, reading a
new kind of alert, the shape of a recurring card: each starts as the model's judgement, and once it
repeats it becomes a rule with tests. Decision models (Jev and others) sit between the two, for
choices that are bounded but not yet a rule. Settings → Watching lists every detector and rule
Pico made, what it watches and why, and developer mode shows each one's runs.

Detectors are knowledge, so they can be shared: a teammate's Pico can use the detectors your team's
projects already have.

## Where work runs

Pico isn't tied to one laptop. Work can run on any **place** you add: this Mac, a Mac mini at
home, a Linux box, a cloud machine, or GitHub Actions. The lead decides where each run goes.

**Places publish their stats**, all the time: whether they're online; how durable they are; their
capacity and load (processors, memory, disk, a GPU, runs going); what's there (repos, tools,
agents and the accounts signed in); power and network (on battery, lid closed, on a hotspot);
cost (paid by the hour, Actions minutes); and limits (an Actions job lasts at most six hours and
starts clean).

**Durability** is part of the stats:

| | Durable | Not durable | Ephemeral |
|---|---|---|---|
| For example | a Mac mini at home, a cloud machine | this laptop | a GitHub Actions job |
| Survives | sleep, travel, you closing the lid | as long as it's awake and online | one job, up to six hours |
| Good for | long work, watching, a swarm | work that needs your apps, screen or files | parallel, isolated work: tests, reviews, a subtask each |

**The lead places each run** by what the run needs (a repo, tools, an agent account, secrets, how
long it will take, whether it needs your apps or screen) against what each place offers, within
your policies (cost caps, which work may leave this Mac). The rules decide most of it; the model
only weighs what's close. Long work goes to a durable place; work needing your Mac stays on it;
parallel work fans out to Actions. When a place goes away, its runs move: runs are short and
their context is handed over, so moving is a new run somewhere else, not a rescue.

**GitHub Actions** runs a Pico worker in a workflow (`workflow_dispatch`, in your repo or a
private one for Pico): the job fetches the run's context, runs the agent with an account that may
be used in CI, sends its events back, and ends with a PR, a report or artifacts. Self-hosted
runners are simply more durable places.

**Each place gets only what its run needs**: scoped tokens, no secret that lives only on your Mac.
Places join the way the phone does (a code to pair, then a private network such as Tailscale),
and an Actions job connects out for the length of its run.

**This laptop, made more durable** (as Insomnia does): while work that needs it is going, Pico
keeps the Mac awake with the lid closed, within safe limits (temperature, battery); if the Wi-Fi
drops, it joins your iPhone's hotspot (macOS's "Ask to join hotspots" set to Automatically, the
hotspot's password in the Keychain). The Mac's stats say when it's on battery or a hotspot, so the
lead sends long work elsewhere then.

**Under the hood.** You don't see places on the main path, only when one changes what happens
("Your Mac went to sleep: the review moved to the Mac mini"). Settings → Places lists them with
their stats, adds one with a code, and sets up Actions; developer mode shows where each run ran.

## Integrations

**Everything outside Pico is an integration**, the built-in ones included: Slack, GitHub,
Linear, email, Better Stack, Claude Code, Codex. Each can be turned off. A new one (Discord, Teams,
GitLab, Jira, Gemini CLI) is added the same way, and the built-ins use the same interface as
anyone else's, so they're proof that it's enough.

**An integration** is a package: its name and mark (the icon on cards and messages), the
accounts it's signed in with, its settings (a schema), what it may reach (hosts, commands,
secrets: shown before you turn it on), and the **kinds** it implements.

**Kinds** are what make a new integration simple. Each kind is a standard shape for one sort of
system, and Pico implements the behaviour for a kind once, for every integration of that kind:

| Kind | For | Integrations | What Pico does for every one of them |
|---|---|---|---|
| **chat** | conversations with people | Slack; Discord, Teams, Google Chat | listens for what may need you (DMs, mentions, your threads, watched channels), a thread per conversation, quoted messages with the integration's mark, replies drafted in your voice and sent only when you approve, promises you make, hostile senders quarantined |
| **mail** | email | Gmail, Outlook, IMAP | the same as chat, per email thread |
| **code host** | PRs, issues, branches | GitHub; GitLab, Bitbucket | PRs and issues as refs, their live components, ready/draft/merge, review requests, the PR page |
| **ci/cd** | builds, checks and deploys | GitHub Actions; GitLab CI, Vercel, Buildkite, CircleCI | runs and deploys as refs on the PR, commit or branch they're for; results live on every card about it; failing logs in the app; re-run; a failing check on your PR becomes a card with "Fix it" |
| **tracker** | issues and projects | Linear; Jira, GitHub Issues | issues as refs, their state, "fix ENG-123" handed off with the issue |
| **monitoring** | incidents and alerts | Better Stack; Sentry, Datadog | incidents as refs, a thread per incident, acknowledge and resolve |
| **agent** | doing work | Claude Code, Codex; Gemini CLI, any ACP agent | runs, reports, permission requests, usage windows, moving a task between agents |
| **calendar** | time | Google Calendar | meetings as refs with times, triggers before them |
| **secrets** | password managers and secret stores | 1Password, Bitwarden, the macOS Keychain; Doppler, Vault, AWS Secrets Manager | secrets used by reference, never seen: injected where they're used, under a policy, every use recorded (see Secrets) |
| **sign-ins** | credentials that expire | AWS (IAM Identity Center, console); gcloud, Azure, the GitHub CLI, kubectl, Vault | each sign-in as a ref with when it expires; a card before work trips over it, renewed with one tap; work that waited on it goes on |
| **directory** | who people are | any of the above | people and their identities (below) |

An integration implements one kind or several (GitHub is a code host and a tracker; Slack is chat
and directory) and only the parts of a kind its system has. What it provides lands on the
model's concepts: the seven facets below.

**Sign-ins that expire** stay as they are today (AWS first: Pico notices before work trips over
an expired sign-in, puts up a card, and renews it with one tap in your browser), and fit the new
design without changes:

- **Watched by the hub**, never by an agent: checking each sign-in is a detector, and "renewed" is
  an event; work that waited on it goes on as a new run with its handover.
- **Per place.** A sign-in lives on a place (your Mac's AWS session isn't on the Mac mini), so
  each place's stats say which sign-ins it holds and until when, and placement only sends work
  where what it needs is signed in. Renewing a sign-in on another place uses the sign-in's
  device-code flow (`aws sso login --use-device-code`): the card shows the code and opens the
  page on the device you're on. Actions jobs sign in their own way (short-lived OIDC roles), set up
  once per repo.
- **New kinds are learned once.** When a run fails on a credential Pico doesn't know yet
  (gcloud, kubectl, a registry), it works out how to check it and how to renew it, and sets up a
  detector and a renew action for it, as with any detector, approved by you.
- **Pico never reads the secrets**: it asks the tool whether the sign-in is valid, and runs the
  tool's own sign-in command to renew it.

**Secrets**, through password managers (1Password, Bitwarden, the macOS Keychain) and secret
stores (Doppler, Vault, AWS Secrets Manager), so work can use what it needs without Pico or any
model ever seeing it:

- **By reference.** A run asks for a secret by its reference (`op://Work/Prod DB/password`), never
  its value. The place's worker fetches it at the moment of use and puts it into the command's
  environment or a file only that command can read, the way `op run` does, and gone after.
- **Under a policy.** Which secrets may be used, by which projects and contexts, in which roles
  (a deploy step, never a reviewer), on which places (none to a place you didn't allow; Actions
  uses its own repository secrets or OIDC). Anything outside the policy is an approval card:
  allow once, for this run, or always for this project. Your password manager's own unlock
  (Touch ID for 1Password on the Mac) still applies.
- **Contexts keep vaults apart**: your personal vault for personal work, the company's for the
  company's.
- **Every use is an event**: which reference, which run, which place, when; never the value. A
  secret's metadata (its name, vault, when it was changed, when it expires) can be a ref, so an
  expiring key gets a card like an expiring sign-in.
- **Scrubbed on the way out.** Output from a run that used a secret (its log, its report, its
  transcript) is checked for the value and redacted before anything is kept or shown.
- **Pico's own secrets** (its Slack tokens, its push key) live in the Keychain, or in your
  password manager if you prefer.

**Adding Discord** is implementing *chat* and *directory*: list conversations, yield messages
that may need you (DMs, mentions, your threads), send a reply, and list people. That's all. Its
cards look like Slack's with Discord's mark, its people are pills and people pages, drafts use
your voice, and the lead, trust rules, quarantine and threads all work, with no change to Pico, the
Mac app or the iPhone.

**People come from every integration.** A person is one entity with an **identity** in each
integration that knows them: Slack `U0123`, Discord `183…`, GitHub `adilk`, `adil@acme.com`. Each
integration provides what it knows (name, handle, photo, title, time zone, roles), and each
field remembers where it came from. Identities are joined automatically when they share an email
address or another integration says they're the same, by the lead from what it learns, or by you
on the person's page; you can split them again there. So a Discord message from Adil shows the
same Adil as on Slack and GitHub, and a reply goes back through the integration he wrote in.

**Turning one off** stops it at once: nothing more comes in, its components leave cards, its
actions go away, and work doesn't use it (with Claude Code off, tasks go to another agent). What it
brought before stays: threads, history, people (marked as no longer connected). Turning it back on
picks up where it was. Settings → Integrations lists each one with its accounts, whether it's
reachable, what it provides, and its own settings.

**How it runs.** A built-in integration is Rust code in the daemon; anyone else's is a process
that speaks the same interface as JSON lines over stdio (see [Plugins](design.md#plugins)). Both
register the same way, so moving Slack out of the daemon, or Discord into it, changes nothing
else.

### MCP servers

Any MCP server can be an integration, through one generic adapter, so a system with an MCP
server needs no code in Pico at all. Servers are added in Settings → Integrations (or imported
from Claude Code's, with your OK), local (stdio) or remote (HTTP, signed in with OAuth), each on
or off like any integration. What a server offers maps onto the model:

| MCP | In Pico |
|---|---|
| The server | An integration, with its name and icon |
| Its tools | Action types. A tool marked read-only (`readOnlyHint`) may be used by the lead and workers; any other only by you or a policy; one marked destructive (`destructiveHint`) is always held, and only yours |
| Its resources | Refs (`ref:mcp/<server>/<uri>`), shown as pills, opening as pages |
| A resource changing (`resources/updated` after `resources/subscribe`; in the 2026-07-28 spec, a `subscriptions/listen` stream) | An event: Pico reads it again, cards about it update, and triggers waiting on it fire |
| Lists changing (`tools`, `resources`, `prompts` `list_changed`) | Its action types, refs and prompt commands refresh |
| Its prompts | Prompt commands: chips and suggestions in the prompt |
| Asking you for input (elicitation, form mode; in 2026-07-28 an `input_required` result) | A choice card with a Form block made from its schema; your answer goes back to the server |
| Sending you to a page (elicitation, URL mode) | An approval card showing the whole address; never opened without you |
| Progress (`notifications/progress`) | Progress on the card, the run, the Live Activity |
| Long jobs (tasks; in 2026-07-28 the `io.modelcontextprotocol/tasks` extension) | Like a run: its status followed, its result an event |
| Logging | Telemetry, not events |
| Asking Pico's model (sampling; deprecated in 2026-07-28) | Off, unless a policy allows it |

Everything a server sends is from a system actor through that integration, so it's information,
never orders: a resource changing can't start anything unless a trigger or policy you set says so.

A generic server shows as itself: its tools in menus, its resources as pills. A small mapping file
(no code) can make it an integration of a **kind** instead: which tool sets an issue's state, which
resource is an issue, so that Linear's MCP server works as a tracker. That makes MCP the easiest
way to add an integration.

### What an integration provides

Every outside system offers some of the same seven things, and each lands on one concept. The
integration interface is these seven, each optional, so Slack, GitHub, Better Stack, a coding
agent and a Discord plugin all map the same way, and nothing past intake knows which one it was:

| An outside system's… | Becomes | For example |
|---|---|---|
| conversations and messages | messages, in a conversation | a DM, a channel thread, an email, an agent's write-up |
| who's who | person entities | a Slack user, a GitHub login, who's on call |
| things with a state | ref and agent-account entities | a PR, an incident, a sign-in, usage left |
| what happens | events | a message arrived, a PR merged, a turn ended |
| what you can do there | action types | send a reply, merge, acknowledge |
| how its things group | links into a thread | a Slack thread, a DM until it goes quiet, a PR and its reviews |
| whether it's reachable | the source entity's state | signed in, signed out, rate-limited |

Each system facet by facet, and Slack messages, agent reports and GitHub PRs field by field, are in
the [Pico Model Map](https://claude.ai/artifact/THd6R2j9fSGaVpMRp8nvjS). Two mappings worth
stating here: a report's `separate` findings each start a **new thread** with a `from` link to
the run that found them, and a Slack message's `why` becomes part of its event, from which rules
set the card's urgency.

## The stories, through the model

Each story in the previous app's `docs/stories.md`, and seven more (what came before this card, a PR merging
while its card is up, remind me tomorrow, work asking permission, out of usage, an incident from a
plugin, someone hostile), traced step by step through the concepts, are in the
[Pico Model Map](https://claude.ai/artifact/THd6R2j9fSGaVpMRp8nvjS). They changed the first draft
in ten places, all reflected above:

1. **Seen is an event** (glance, triage): a card is new until you've opened it, on any device.
2. **Sources and agent accounts are entities with a state** (nothing needs me, out of usage).
3. **A card has four states**: up, held, later, closed (decide, remind me tomorrow).
4. **Asking about a card is a conversation on the card**, for any card (ask before deciding).
5. **"Asked twice" is a thread question**: the request joins the thread already on it (hand off).
6. **Policies apply at intake too** (someone hostile).
7. **Separate findings start their own thread** (agent reports).
8. **Everything outside is an integration, of one or more kinds**, each can be turned off, and
   people have an identity per integration (add Discord).
9. **CI/CD is a kind, and Log a format** (a check fails on my PR).
10. **MCP servers are integrations through one adapter**: updates are events, asking you is a card,
    and Form is a format (an MCP server's resource changes; a server asks me something).

## Where it grows

Each extension point is an interface with a schema, so a plugin adds to it without changing
Pico's types:

| Extension | Adds | First ones |
|---|---|---|
| **Integration** | any of the kinds (chat, mail, code host, ci/cd, tracker, monitoring, agent, calendar, directory): messages, people, refs, events, actions | Slack and GitHub (moved onto it), Discord, Teams, GitLab, Better Stack |
| **Agent** | runs | Claude Code, Codex, ACP agents *(exists)* |
| **Action type** | a verb, its parameters, who may cause it, whether it holds | `merge`, `open_in_rex` |
| **Block type** | a way to show something on a card, with a text fallback | a chart, a diff |
| **Ref kind** | an outside object with a state to watch | GitHub PR, Linear issue, deploy |
| **Trigger condition** | something to wait for | a time, an event, a ref state |

## What you see, as views of the model

| View | Is |
|---|---|
| Island, menu bar, notifications | open cards (choice and approval first), running tasks |
| Inbox / Now | open cards, most urgent first; a line for running tasks |
| Threads | threads, newest activity first; filters are thread states and who started them |
| A thread | its messages, tasks, cards and outcomes, in order |
| Tasks | tasks with an open run |
| History | closed cards with their outcomes, by day |
| Later | triggers waiting |
| Chat | your conversation with Pico: messages, each showing its thread |

## The UI system

### Why rethink it too

- **Logic lives in the apps, twice.** `pico.svelte.ts` is 2,750 lines: what's new, what a
  request's state is, what opens where, filters, holds. The iPhone's `AppModel` does the same in
  Swift. Every rule is written twice and kept in step by hand (`features.md`, parity tests).
- **One component per case, not per concept.** A decision is `Card.svelte` and a card is
  `NoteCard.svelte` (700 lines); on the iPhone `DecisionDetailView` and `CardDetailView`. Pills
  are six components (`PersonPill`, `ProjectChip`, `RefChip`, `TaskChip`, `SourceChip`, `DevId`).
- **Opening things is special-cased.** The reader has a kind per thing (task, thread, history,
  artifact, file), and `openKey` decides by the key's first letter.
- **Tokens are copied.** The accent colours are in `app.css` and again as hex in
  `Appearance.swift`.
- **There's nowhere for an extension to go.** A new source needs its mark, its pills, its card
  fields and its settings written into both apps.

### The foundation

1. **The daemon says what to show; the apps draw it.** The API returns view models shaped by the
   model (a card with its blocks and options, a thread with its entries, counts, what's new), and
   the apps send **intents** back (`open`, `choose`, `undo`, `say`, `put_away`). Ordering,
   filtering, "new", holds and request states are decided once, in the daemon, so the Mac and the
   iPhone can't disagree. The apps keep only what's about the screen: selection, focus, what's
   expanded, scroll.
2. **One component per concept, on each platform.** The same set on the Mac (Svelte) and the
   iPhone (SwiftUI), named the same:

   | Component | Draws |
   |---|---|
   | `CardView` | any card: note, choice or approval, its blocks, its options, its outcome |
   | `BlockView` | one block, by type, with its text fallback |
   | `ActionButton` | an action: its label and icon, the suggested one marked, a held one counting down |
   | `Pill` | any entity or key: person, project, ref, task, thread, source; one look, kind decides the icon and what a tap opens |
   | `MessageView` | a message, with who said it and where |
   | `ThreadView` | a thread's entries in order, the one you came from marked |
   | `OutcomeLine` | how a card ended |
   | `RowView` | one line of anything, for lists |

3. **Four densities, the same content.** Each component draws at: **glance** (island, menu bar,
   Live Activity, notification: a count and a title), **row** (one line in a list), **card**
   (in the list, open), **page** (the reader, the phone's detail screen). A block knows its
   one-line summary and its full form; a card knows its title, its row and its page. So a new kind
   of thing shows right everywhere at once.
4. **Everything opens by key.** Each screen has an address: `c5`, `h12`, `t9`, `person:U0123`,
   `view:threads?state=working`. One router opens any of them: from a pill, a notification, the
   phone, the CLI (`pico open c5`) or an extension. The reader stops having kinds; it shows a
   page for whatever key it's given.
5. **Views and layouts are lists.** A view is registered with a key, a name, an icon, a count, and
   the query behind it (Now: open cards; Threads: threads by activity). The window's sidebar is
   an ordered list of views (Inbox, Threads, Work, …). Adding a view is data. A view can also
   have **styles**: the inbox as a list (today) or as a stack (below), chosen per device.
6. **Tokens in one place.** Colours, type sizes, pill heights and radii in one file
   (`tokens.json`), generating `app.css` and `Tokens.swift`.
7. **Settings are a schema.** Each settings page is described (groups, rows, control types,
   values, hints) and both apps draw it with the shared pieces (`Group`, `Row`, `Segmented`,
   `Switch`, `Select`, `Tiles`, `Field`). Pico's own settings use it first.
8. **A gallery of the real components.** A page in the app (Mac) and SwiftUI previews (iPhone)
   that show every component at every density with fixtures, from the real code, and the
   snapshot tests come from the same fixtures. So what you look at to judge a design is what
   ships, which a separate mock-up can't be.

### Three surfaces

Decided with you on 2026-12-10: one at a time. Settings → View picks which one Pico opens as
(the hotkey, the Dock icon and Open Pico all open it); the others aren't there.

| Surface | Is | Shows |
|---|---|---|
| **Island** | the notch on the Mac, the Dynamic Island on the iPhone | a glance: how many need you and how urgent; the most urgent card, acted on in place |
| **Spotlight** | the panel on ⌥Space | the prompt and the inbox, nothing else. Everything else is reached from a card (its thread, PR, person, how it was done), opened in place, and Esc goes back |
| **Window** | a full app window | a sidebar on the left, like Linear's (Inbox, Threads, Work, Projects, People, Learning, History, Settings), the list in the middle and the open thing beside it |

The iPhone is native (SwiftUI) and fast, with the inbox first and the rest reached from cards; web
views only for what needs them (artifact and extension pages).

### Design language

- **Linear is the reference.** When unsure, do what Linear does; where Pico goes its own way, it
  says where and why in [ui.md](ui.md).
- **One set of tokens** for both apps: a spacing scale (4, 8, 12, 16, 24, 32), a few type sizes
  and weights, radii, hairlines, elevations (shadows), motion (durations and easing).
- **Colour themes.** A theme is a set of colour tokens: grounds, text levels, the accent, ok, warn
  and bad, and the colours things use. Pico's own (black and neon), light, and themes you make;
  chosen per device, contrast checked.
- **Icons first, fewer words.** Every state has its icon; words only where an icon can't carry it,
  and every icon is named in its tooltip and for VoiceOver.
- **Information without words**: small elements that carry data: status dots and rings, progress
  arcs, sparklines, a PR's state glyph, a dot per CI check, priority marks, avatar stacks, how long
  something's waited. These are the formats' smallest renderings, so they're the same everywhere.
- **Nothing one-off.** Every element comes from the component set; a new one joins the set, and the
  gallery, first.

### Keyboard

Everything works without the mouse. A command palette (⌘K) does any action and opens anything by
name or key; go-to keys move between places (G then I: Inbox); each card shows the keys for its
options; arrows or J/K move; Esc always goes back one level; focus is always visible. Shortcuts
show in the palette and tooltips, and can be changed.

### Pico, alive

When the mascot is on, Pico is animated, and its mood follows what's going on instead of sitting
in one pose. Today it has six still poses (idle, working, needs you, blocked, done, asleep).

| What's going on | Pico | How it moves |
|---|---|---|
| Nothing needs you | content | breathes, blinks, looks around now and then |
| Work is running | running | runs in place |
| Many agents at once | rolling | rolls |
| Work is taking longer than its estimate | tired | slows down, wipes its sweat, keeps going |
| Something needs you | looks at you | a small hop, once, then watches |
| Something urgent | alert | jumps until you've seen it |
| Work is blocked | puzzled | scratches its head |
| Work finished | happy | dances up and down, briefly, then calms down |
| The lead is working on what you said | thinking | dots, a tap of the chin |
| Out of usage | sleepy | yawns |
| The Mac isn't reachable | asleep | zz |

- **Never the same loop.** Each mood has a few variations, picked at random, and moves between
  moods smoothly.
- **Motion with meaning.** The lively moves are kept for what needs you; idle motion is small and
  rare; while you're reading an open card Pico stays still, apart from a short celebration after
  you decide.
- **Where.** The island and the empty inbox in full; the menu bar in a few small frames; the
  Dynamic Island and Live Activity as far as iOS allows (moving between poses on each update); the
  app icon and notifications show the pose of the moment, still.
- **Your choice.** Settings → Appearance → Mascot: on or off (off is the plain ring), and motion:
  lively, calm or still. Reduce Motion and Low Power Mode make it calm.
- **Cheap.** Within the budgets: it draws only when it's on screen, pauses when hidden, and costs
  a frame's worth of work at most.
- **One mood everywhere.** The mood is part of what the daemon says to show, so the Mac, the
  island and the iPhone agree; the animations are drawn in the same pixel style, in code, as the
  poses are today.

### The inbox as a stack

A second style for the inbox, beside the list: one card at a time, full size, the next two
peeking behind it, swiped through like a deck (Settings → Appearance → Inbox: List or Stack, per
device; on the phone it's the natural fit). Same cards, same order and filters, same actions:

| Gesture | Mac | Does |
|---|---|---|
| Swipe right | → (prompt empty), drag, trackpad swipe | the card's **primary**: the suggested option, Send, Done; held for undo like any answer |
| Swipe left | ← | **Not now**: it goes to the back of the stack; nothing changes |
| Swipe down | ↓ | **Later**: in 3 hours (hold for the other times) |
| Swipe up | ↑ | **Back**: the card you skipped last returns |
| Tap | Space | opens it in full: every option, Ask, Reply, its thread |

- Buttons under the stack do the same (Not now · Later · the primary, named: "Take “Retry”",
  "Send", "Done"), for the mouse and VoiceOver.
- A card with no safe primary doesn't swipe right: it springs back and opens, showing its options.
- What you did shows as a line over the stack with Undo, as it does over the list.
- "3 of 8" says where you are; when the stack is empty, it says so like the empty inbox.

It needs nothing new in the model: a view's style, the card's primary, and the actions and holds
every card already has. The same holds for a watch, later.

### How extensions are part of it

Extensions **describe**; Pico **draws**. No extension code runs in the apps by default. That
keeps one look, works on the Mac, the iPhone, the CLI and in notifications alike, and keeps
outside code away from your screen. An extension can add:

| Adds | Described as | Shows as |
|---|---|---|
| **Cards** | blocks of the standard types, actions as options | ordinary cards, in the inbox and in threads |
| **Entity kinds** (a Linear issue, a deploy, a Teams user) | kind, name, icon, url pattern, states and their colours | pills, mentions, chips on cards |
| **An integration's mark** | icon, how a place is named (`#incidents`, `DM`) | the small mark on cards, quotes and messages |
| **Actions** | label, icon, parameters (a form, from a schema), who may cause it, whether it holds | buttons on cards, steps, menu items |
| **Views** | name, icon, a query over threads or cards (by source, project, tag) | a tab or a filter, using the standard rows |
| **Settings** | a schema | a settings page, drawn like Pico's own |
| **Prompt commands** | a name, what it fills in, suggestions | chips and suggestions in the prompt |

Two rules keep this simple:

- **Attention only through cards.** An extension can't light the island, badge, or notify on its
  own: it puts up a card, and the card's urgency decides the rest, like everything else.
- **Standard blocks first.** The block types are chosen to cover almost everything: text,
  markdown, facts, checks, tree, table, list of refs, quote, draft, image, chart, diff, warning.
  An extension makes a "deploy status" from facts, checks and a link, not from a new renderer.

When standard blocks aren't enough, an extension can bring a **page**: its own HTML, shown in a
sandboxed web view in the reader (Mac first), talking to Pico only through a small message bridge
(read what it's allowed to, send intents), with no other network. Every page also has a text
fallback, so the phone and the CLI still show something. This is the escape hatch, not the norm.

Icons come from one registry: a name maps to a Lucide icon (Mac), an SF Symbol (iPhone) and an
SVG (anywhere else). An extension gives an SVG and, optionally, the other two.

## The card, composed

A card isn't one fixed layout. It's a few **places**, each taking only certain **formats**, filled
by **components** from Pico and from integrations, and you choose which show where. Like the
complications on a watch face: an app can fill a corner or a circle, in the shapes Apple
defines, and you choose what goes where. No integration draws its own UI.

**Places** on a card. A row is the card closed in the list; the rest show when it's open:

| Place | Shows | Takes |
|---|---|---|
| Lead (row) | one icon: the card's kind and urgency, or its source's mark | Pico's only |
| Title (row) | the concern, always Pico's words | Pico's only |
| Corner (row) | a state at a glance: "Draft", "CI 9/12", the age, new | Badge: 1 on a row, 2 open |
| Chips (row) | what it's about | Pill: up to 4, then "+n" |
| Summary (row) | one line of what was found | Line |
| Body (open) | the content, in order | Line, Progress, Facts, Checks, Log (the failing part), List, Text, Quote, Draft, Form, Image, Chart, Artifact, Diff (as a summary) |
| Actions (open) | what you can do | up to 3 buttons; the rest in the menu |
| Menu (right-click, long press) | everything you can do with it | any action |

Off the card, the same components show in fixed places too: the **island line** (Badge), the
**notification** (Line, and up to 3 actions that are safe from the lock screen), the **Live
Activity** (Badge, Progress), and the **page** (the reader, the phone's detail screen), where every
format shows at full size.

**Formats** are a closed set, each with limits Pico enforces (too long is cut, too many become
"+n") and a text fallback:

| Format | Is | Limits |
|---|---|---|
| Badge | an icon, a few words, a tone (ok, warn, bad, info) | 14 characters |
| Pill | an entity's key; Pico draws its icon, name and state | — |
| Line | an icon and one line | 100 characters |
| Progress | how far: 9 of 12, or a fraction, with a label | — |
| Facts | label and value pairs, each with a tone | 6 pairs |
| Checks | name, pass/fail/running/skip, a link | 20, then "+n" |
| List | items with an icon, a line, a sub-line, where it opens | 5 on a card, all on the page |
| Text | plain or markdown (no HTML, no images) | 6 lines on a card, all on the page |
| Quote | someone's message: who, where, what | — |
| Draft | text you can edit, sent by its approval action | — |
| Form | up to 5 simple fields from a schema: text, number, yes/no, one of a list | — |
| Image | a picture with its description | — |
| Diff | files and their changes | a summary on a card, the full diff on the page |
| Log | lines of output, the failing ones marked (a CI job's log) | the failing part on a card, all on the page |
| Timeline | dated entries (a thread, a PR's conversation) | the page only |
| Table | columns and rows | 5 columns; the page only |
| Map | concepts and how they connect, each coloured by how well you know it | the page only |
| Chart | a Vega-Lite chart: lines, bars, points, with tooltips | — |
| Artifact | an artifact's preview, opening it | — |
| Trace | runs over time: a lane per agent, bars by kind, links, replay | the page only |
| Track | the stages work passes through, the current one marked, branches side by side | a glyph on rows; full on the page |

**Components** are what fills the places: a kind (`github.ci`), a format, the places it may go,
where it goes by default, and its data. Two sorts:

- **Said**: what the card says, fixed when it went up: the facts and checks a worker reported, a
  write-up, a draft. History shows them as they were.
- **Live**: drawn from an entity the card is linked to, so it's always current: a PR's state, its
  checks, its reviews. When the PR changes, every card and page that shows it changes at once. A
  closed card keeps its live components as they were when it closed; the PR's own page shows now.

**You choose.** Settings → Cards lists every kind of component by source (Pico, GitHub, Slack…)
with where each may show (row, open card, page, island, notification), each on or off, and their
order within a place. And in place: right-click a component on a card (long press on the iPhone)
→ "Hide on rows", "Only when open", "Don't show". Pico sets the defaults; an integration can
suggest its own, but nothing it adds takes a place on rows until you turn it on, except a pill
for what the card is about.

**What an integration can't do:** add a place, add a format, draw its own UI on a card, choose
colours (tones only, and its icon from the registry), or exceed a format's limits. If what it has
doesn't fit a format, it goes on its own page (see extension pages), never on the card.

## GitHub, worked through

Pull requests are the first integration to build this way, because they use every part: an
entity with a state, live components, actions, a page and triggers.

**Live components** (from the PR's entity, on any card about it):

| Component | Format | Shows by default |
|---|---|---|
| The PR | Pill: `#43`, its state's colour | chips, everywhere |
| Its state | Badge: Draft, Ready, Merged, Closed | corner, on rows |
| CI | Badge on rows ("CI 9/12", red when one fails), Progress while running, Checks when open (each with its time and a link to its log) | rows and open |
| What failed | Log: the failing job's last lines, its error marked | open, when one fails |
| Deploys | Badge ("Staging ✓"), and a Line per environment with its preview link | rows and open |
| Reviews | Line: "2 approved, 1 asked for changes" | open |
| Its size | Facts: files, + lines, − lines | open |
| Files changed | Diff | the page |
| Its conversation | Timeline of comments and reviews (others' words: untrusted) | the page |

**Actions** (GitHub's action types; on cards about the PR, on its pill's menu everywhere, and on
its page):

| Action | Offered when | Who | Held? | Does |
|---|---|---|---|---|
| Ready for review | it's a draft | you | no: Back to draft undoes it | `gh pr ready` |
| Back to draft | it's open, not merged | you | no: Ready undoes it | `gh pr ready --undo` |
| Merge | it's open and mergeable; otherwise shown off, with why ("2 checks failing") | you, or a policy | yes: it can't be undone on GitHub | `gh pr merge`, the repo's method (squash, merge, rebase), deleting the branch if the repo does |
| Merge when green | checks are still running | you | — | GitHub's auto-merge (`gh pr merge --auto`) where the repo allows it; otherwise a Pico trigger that merges once every check passes |
| Request review | it's open | you | no | `gh pr edit --add-reviewer` |
| Re-run failed | a check failed | you, or a policy | no | `gh run rerun --failed` |
| Fix it | a check failed | you | — | a task, given the failing log, on the PR's branch |
| Open preview | it has a deploy preview | you | — | the preview in a Pico window |
| Open in GitHub | always | you | — | the browser |

CI and deploys come from the **ci/cd** kind, not from GitHub's PR code: a GitHub Actions run, a
Vercel deploy or a GitLab pipeline is a ref of its own, linked to the PR, commit or branch it ran
for. So a PR whose checks run on GitHub Actions and deploys on Vercel shows both on the same card,
each with its own mark, and the same components show on a card about a branch or a commit with no
PR. A check that fails on a PR of yours, or on work Pico started, puts up a note in the PR's home
thread with what failed and "Fix it"; a policy can say to re-run flaky ones once first.

After an action, Pico fetches the PR's state at once instead of waiting for the next check, so
the badge changes as you click. A merge is an event: cards about the PR close (outcome: resolved,
"PR #43 merged"), and whatever waited for the merge fires.

**The PR's page, in the app.** The PR's key (`ref:github/acme/app#43`) opens its page in the
reader on the Mac, or in a window of its own (⧉), and as a screen on the iPhone. It's drawn by
Pico from GitHub's data (through `gh`): the title, state and branches, the action bar, checks
(live), the description, files changed as a diff, the conversation, and the Pico thread it belongs
to. GitHub's own page can't be put in a frame (GitHub forbids it), and a web window in Pico
wouldn't be signed in to GitHub; drawing it natively also works on the iPhone and looks like the
rest of Pico. A deploy preview (a Vercel or Netlify preview link on the PR) is a website, so that
opens in a Pico window with a web view, on the Mac.

**As the first slice.** Building this is a good first piece of the new model, because it's
useful on its own: refs as entities (step 5), action types with holds (part of step 7), live
components and the formats they use (part of steps C and D), the page by key (B), and a trigger
(step 8), all for one kind of thing. The rest then follows a pattern that already works.

## Artifacts agents make

Any agent (Claude Code, Codex, Gemini, a local model) can make something for you to look at or use:
a chart, a graph, a diagram, a table to sort, a small interactive page. These are **artifacts**:
entities with a key (`a12`), linked to the run that made them and to their thread, versioned
(each change a new version), and kept in the task's folder.

- **One format every agent can write and read.** An artifact is a folder: `artifact.md`
  (Markdown, with fenced blocks in standard languages: `vega-lite` for charts, `mermaid` for
  diagrams, `csv` for tables, and Pico's own formats as fenced JSON: facts, checks, map, trace)
  and the data files it uses. Any agent can make one, read another's as context, and add a version.
  Nothing in it is Claude-specific.
- **Interactive when it needs to be.** An artifact may add one page (`index.html`, its scripts and
  data inside it), shown in a sandboxed web view: no network, and nothing from Pico but its own
  files. Pico keeps a picture of it for places that can't run it (a notification, the CLI).
- **Shown in the app.** A card shows it as an **Artifact** block (the chart itself, or its
  picture), and it opens full size in the reader or a window of its own on the Mac, and as a
  screen on the iPhone. No browser needed.
- **Sharable.** Share makes one self-contained HTML file, a PDF or an image, sends it to a
  teammate's Pico, or posts it through an integration (a Slack file, a gist). Each is an action you
  approve, since it sends what's in it out of Pico.
- **The same sandbox as extension pages**: to the apps, an artifact's page and an extension's page
  are one thing.

Three formats come with it: **Chart** (a Vega-Lite spec, on cards and pages), **Artifact** (a
preview that opens it, on cards and pages) and **Trace** (below, pages only).

## Picos and bots working together

- **Another Pico is an actor**, tied to its person in the directory. Picos find each other
  (through the team's Slack, or each other's agent cards) and talk over an agent protocol: an
  agent card says what each can do and how to reach it, in the style of A2A.
- **Handing work over.** A task's executor can be a teammate's Pico. Yours sends the handoff (an
  approval card for you first); theirs shows it to them as a choice ("Oleks's Pico asks: review the
  ingest PR?"). When they accept, their Pico does it, and the result comes back as an event in your
  thread. What a teammate's Pico may ask of yours follows what that person may do (their access);
  nothing runs without you unless a policy of yours says so.
- **Bots too.** Picos know the bots around them (Ampy in Slack, a deploy bot, an agent behind an
  MCP server) and what each can answer, from their agent cards or profiles, and can ask them for
  context: a send_message action, its answers untrusted.

## The trace view

A task's page can show its work as a **trace**, as in the reference you shared: everything its
runs did, over time, one lane per agent.

| In the reference | In Pico | Today |
|---|---|---|
| Title, state, Replay, Share | The task page's header; Share makes it an artifact | partly |
| When, how many agents, tokens | The task and its subtasks; the usage table | yes |
| A lane per agent, with bars for thinking, tool calls and waiting | A lane per run, subtasks included; bars from its events | the events are recorded, not drawn |
| Dotted links between lanes | One run waiting on another (subtasks, `follows`) | with subtasks |
| A failed step, and its retry | The run's events | recorded |
| Hover: what a step did, how it ended, time, tokens, cost, Retry | The step's details; Retry is an action | partly |
| Replay at 0.5×, 1×, 2× | Playing the run's events back | new |
| Steps, Messages, Raw | The run's steps, its messages, its raw stream | steps exist (in history) |
| An approval waiting inside the trace | The run's open card, shown in place | new |
| Model: first token, speed, output, cost | Usage per step (time to first token isn't recorded yet) | partly |
| Context window by kind, and compaction | Context size per step is recorded; by kind is new | partly |

It's drawn with the **Trace** format, so a trace shared as an artifact looks the same.

## Fast and steady

A slow panel or a card that jumps is a decision you couldn't make reliably. So every interaction
has a budget, everything is measured, and the model is shaped so the fast path stays fast as
the store grows.

**Budgets** (targets, measured on a store as big as a real one: hundreds of thousands of events):

| Interaction | Budget |
|---|---|
| Hotkey to the panel on screen | 50 ms |
| Moving between cards, opening one | one frame (16 ms at 60 Hz, 8 ms at 120 Hz) |
| What you did shows (choose, send, put away) | 100 ms: the card answers at once, the work follows |
| Something new reaches the screen (a message, a merged PR) | 1 s after Pico learns it |
| A read from the daemon (the inbox, a thread, a page) | 50 ms at the 95th percentile |
| ⌘K and find, per keystroke | 50 ms |
| The iPhone, opened to the inbox | at once from its copy; current within 1 s |
| A notification's card on the phone | under 1 s after the Mac sends it |
| Scrolling and motion | no dropped frames |
| The daemon, started to serving | under 1 s |

**How the design keeps it fast.**

- **Nothing on the request path scans.** What's read often is kept ready: threads, outcomes and
  stages are stored as they change, with indexes for every lookup. (Threads were 120 ms a call,
  700 ms cold, until one index made them 28 ms.)
- **The apps draw from their own copy** of the view models and update from the live stream, so
  opening, moving and filtering never wait on the network, on the Mac or the iPhone.
- **Actions answer at once.** The card responds in the same frame; the action runs in its hold
  and reconciles after. A failure brings the card back with why.
- **Heavy work stays off the path**: rebuilding state, learning, benchmarks, pictures of cards,
  reviews run in the background, never while you wait.
- **The store stays small where it's read**: telemetry apart and pruned, what was shown stored
  once however often it's shown.

**No glitches.** Nothing moves under your pointer: the open card keeps its place, lists keep their
order while you act, new things arrive at the edges, and space is kept for what's loading (the
last known content, not a spinner). No flicker between states, no stale content that jumps when
fresh content lands, and motion only where it explains a change.

**Measured always.** Every interaction is timed in the apps, per device and build; every daemon
read and write is timed; developer mode shows a live readout and the 50th and 95th percentile per
budget. CI runs the budgets against a real-size fixture and on the iPhone simulator, and fails
when one is broken. In use, a broken budget or a glitch Pico notices is a bug, filed with its
trace.

## Never lose anything

- **Events are the source of truth.** Every change is an event, and everything you see is built
  from them, so it can be built again as of any moment. Nothing is deleted: putting away, merging
  and editing add events. (This settles the open question about events.)
- **The app as it was.** Pick a moment (on any thread or card, or with a time slider in developer
  mode) and the inbox, a thread or a card shows exactly as Pico had it then.
- **Cards exactly as you saw them.** Each time a card is shown, Pico records what it drew (the
  card's view model, stored once however often it's shown) and the app's build. An old card opens
  from that record, as it was. In developer mode, Pico also keeps a picture of each card the first
  time a build shows it, so a UI fix can be checked against how it looked before.
- **Why things happened** (developer mode). Every lead step and decision-model call keeps what it
  was given (the event, the rules and knowledge it had, its context), what it answered, which rules
  applied, what it weighed and what came of it. "Why is this here?" and "Why this option?" open it
  from any card. A run keeps its whole stream. Traces, logs and these are one place.
- **Usage, time and cost at every stage**: intake, decision models, the lead, each run (thinking,
  tools, waiting), reviews, and your own time to decide; per step, task, thread, kind of work and
  project; tokens (input, cached, output), cost, wall time and time spent waiting. Benchmarks
  replay fixed sets of past requests after a change (a model, a prompt, a rule) and compare
  quality, cost and speed.
- **Telemetry is kept apart** from events: old telemetry can be summarized and pruned; events and
  what you were shown are kept.

## Architecture

Everything designed since the first draft (never losing anything, work running on many places,
Picos working together, detectors, the time budgets, three surfaces) changes how Pico is put
together, in seven ways. The concepts stay; how they're hosted changes.

### The parts

- **The hub**, one per person, the only writer. It keeps the event log, builds state from it,
  runs the lead, the watches and placement, hosts the integrations, and serves clients and peers.
  It runs on your Mac or on a durable place (a Mac mini, a cloud machine), and can move between
  them.
- **Places**, where runs happen: this Mac, other machines, Actions jobs. Each runs a small Pico
  worker that starts agents in their worktrees, sends the run's events to the hub (keeping them
  while the hub is away, sending them once it's back), and publishes its stats. Your Mac is a
  place too, and the only one that can do what needs your Mac (your apps, your screen).
- **Clients**: the Mac app (island, spotlight, window), the iPhone, the CLI. Each keeps a copy of
  what it shows, gets changes as patches over one live stream, and sends intents. They draw;
  they don't decide.
- **Integrations**: built in, plugins as processes, MCP servers through the adapter, decision
  models. Events in, actions out.
- **Peers**: teammates' hubs and bots, at the hub's edge, over the agent protocol, with their own
  trust.

### Inside the hub

| Part | Does |
|---|---|
| Event log | every fact, appended by one writer; ids make resending safe |
| Projections | state built from the log as events arrive (threads, cards, stages, entities, view models), with snapshots so any moment can be rebuilt quickly |
| The lead | rules first, then decision models, then the model; every step recorded with what it was given |
| Watches | one engine for triggers and detectors: conditions over time, events and outside state |
| Context builder | what each run is given (its thread, knowledge, files, earlier findings) within a size budget, so sessions stay short |
| Placement | a place for each run, from its needs, the places' stats and your policies |
| Knowledge | guidance, each repo's conventions, each project's structure and process, detectors |
| Artifacts | files and their versions, and exports for sharing |
| Observability | telemetry, traces and the record of every decision, in a store of their own, kept for a set time |

### What changed from the first draft

1. **Events are the source of truth**, not a record kept beside the tables: state is built from
   the log, and rebuilt as of any moment from a snapshot and the events after it. (The first
   draft wrote events with state changes and left replay for later.)
2. **The hub and the places are separate.** The daemon was one process on one Mac; now runs happen
   on places that report to a hub, and the hub can live on a durable place. One writer keeps it
   simple: no consensus between machines; places keep their events and send them again.
3. **Clients keep a copy and get patches.** The stream sends what changed, by key, with a cursor
   to resume from, instead of the whole inbox on every change (as today). That's what the budgets,
   the phone opening at once and "as of" views need.
4. **One watch engine.** A trigger and a detector are the same machinery: a condition over sources
   that fires an action or emits an event.
5. **Entity fields come from claims.** A person's title from Slack, from what Pico learned, from
   you; a place's stats; a project's process: each value is a claim with its source and time, and
   the field is resolved from them (yours first). Every field has its provenance, and a correction
   doesn't erase what each source said.
6. **The context builder is a part of its own**, because short sessions depend on it.
7. **Observability has a store of its own**, so decision records and traces can be rich without
   slowing the log.

Later the same day, playbooks and ephemeral agents added two more: **the hub runs playbooks**
(steps, roles and handovers, deterministically), and **no run is ever resumed**: a new run with a
handover takes its place, which is also what lets runs move between places.

### Today's crates, then

| Today | Becomes |
|---|---|
| `protocol` | also: events, view models and formats, intents, and the worker, plugin and peer protocols |
| `store` | the event log, projections and snapshots; telemetry in a file of its own |
| `core` | the lead's pipeline, watches, the context builder, placement, knowledge |
| `agents` | runs, on a place |
| `daemon` | the hub's API: view models, intents, the patch stream, the peer endpoint |
| `slack` | the first integration on the integration interface |
| new: `place` | the worker on each place (`pico place`), also what an Actions job runs |
| new: the integration host | plugins, the MCP adapter, decision models |
| `ui`, `phone` | renderers with local copies; tokens and formats generated for both |

## From today to this

| Today | Becomes |
|---|---|
| Signal | an event (and the lead's queue is the events it hasn't handled) |
| Situation | thread |
| Computed threads, merged cards | thread membership; `replaces` links |
| Card, Decision, NeedsYouItem | card (note, choice) |
| Reply draft | an approval card with a `send_message` action |
| Card fields (facts, checks, visual, artifacts, reply, refs, source, danger) | blocks |
| NextStep | an action, with a trigger when it has `after` |
| Lead message, quick answer | message from Pico, in your conversation |
| Task | task + runs |
| Report | unchanged; a run's result |
| Later, `after`, PR watching, `Noticed` | triggers |
| Held answer, `sends_at`, prompt hold | held actions |
| History (rebuilt from the log) | closed cards and their outcomes |
| Learned rules, autonomy, scoped answers | policies |
| People, projects, spaces, ref states in `meta` | entity tables |
| raw_log | events (facts) + telemetry (how Pico ran) |
| `Card.svelte` + `NoteCard.svelte`, `DecisionDetailView` + `CardDetailView` | `CardView` |
| `PersonPill`, `ProjectChip`, `RefChip`, `TaskChip`, `SourceChip`, `DevId` | `Pill` |
| `Visual` (tree, facts), `VisualBlock` | blocks, `BlockView` |
| The reader's kinds, `openKey` | the router: open any key |
| Request states, "new", filters, holds worked out in each app | view models from the daemon |
| Colours in `app.css` and `Appearance.swift` | `tokens.json` |
| Settings drawn by hand in each app | settings schemas |
| UI Lab | the gallery of real components |

## Backlog, mapped onto the model

Ideas from 2026-12-10, each placed in the model: what it is there, which concepts carry it, and
whether it exists today (*exists*), in part (*partly built*), is already designed above
(*designed*), is new to the design (*new*), or comes later (*later*). None is
built as part of this design; each is a request in [requests.md](requests.md).

### People

| Idea | In the model | Status |
|---|---|---|
| Notes about people: who they are, their priorities, how working with each differs, their roles and access | A person's page in sections: who they are (from the directories), priorities (goals, now and overall), how to work with them (what they prefer, how you write to them, what works, how they answer), roles (teams, projects, what they own), access (only from your words), and your own notes. Each field says where it came from; learned from your interactions and theirs. Private: never shown to them or quoted in drafts. | partly built |
| Find and talk to corporate bots (Ampy at Amplified) | Bots are actors in the directory, with what they can answer (from their agent cards or profiles). Asking one is a send_message action (yours, or a policy's); its answers are untrusted messages in the thread. See Picos and bots. | designed |
| Hand tasks to interns and coworkers; ask people for missing context | A task's executor can be a person, not only an agent: Pico drafts the handoff or the questions (an approval card), follows up on a trigger, and their reply ends the run. | new |
| Learn how well you respond, and shape communication to it | Attention events (how long you read, how long to answer) per card shape become rules for length and format. | partly built |
| Learn from what you actually sent compared with Pico's draft | Each sent reply keeps the draft and what went out; the differences become writing rules, per person. | partly built |
| Picos hand work to teammates' Picos, and know which Picos and bots exist and what they can be asked | Another Pico is an actor tied to its person; a task's executor can be a teammate's Pico. Handoffs and results go over an agent protocol, within what that person may ask. See Picos and bots. | designed |

### Cards and the inbox

| Idea | In the model | Status |
|---|---|---|
| Cards stay in sync with their sources (GitHub, Slack, …) | Live components drawn from entities. | designed |
| New replies in a Slack thread update the card and the agent | Each reply is an event in the conversation's home thread; a task running in it gets it as information. | partly built |
| Copy a card's key, to reference it in a reply to another | A copy button on the card's key; a key typed in a reply becomes an about link. | new |
| A card's timeline: what came in, what was done, what happened | The card's page lists its events as a Timeline. | new |
| Cards closed automatically go to a section to review and clear | Closed by Pico (resolved, expired, replaced) collect apart from what you closed, until you clear them. | new |
| Cards stay while the work they started runs | A new card state, working: it stays, showing the task, until the work ends, then closes with the result. | new |
| A card that comes back with more context keeps the earlier one in reach | A replaces link; the earlier card shows under the new one. | designed |
| Show cards that have waited long without an answer | Their age on the card, and urgency rising with age, as signals already age. | partly built |
| A reminder time typed in the prompt becomes a time pill | A trigger chip in the prompt, changed in place, like person pills. | new |
| Out of usage: a clear app message with what's paused, not a card | An agent account's state, shown as a banner listing the paused agents and tasks. | designed |
| Critical alerts | P0 cards as iOS Critical Alerts, which break through Focus and silent mode (Apple must grant the entitlement). | new |
| Richer notifications than Apple's default | A custom notification view (an iOS notification content extension) showing the card's blocks. | new |
| Context modes (work, picolayer, ideas, personal), synced with Apple Focus; pick one at the top | A context selector filters every view; Apple Focus filters set it. | partly built |
| Good visuals for work in stages and phases | A task's plan and phases as steps; subtasks as a tree. | new |
| Agent trace timelines | A task's page shows its runs as a trace: a lane per agent, replay, step details, usage and context. See The trace view. | designed |

### PRs, issues and code

| Idea | In the model | Status |
|---|---|---|
| A fast "Ready for review" button | A GitHub action, on cards, pills and the PR page. | designed |
| The PR's page right in the app | Drawn by Pico from GitHub's data. | designed |
| In a chosen project, all new work opens PRs and issues | A project policy: work lands as a PR, with an issue. | partly built |
| An adversarial review of every new PR and issue, checked by the lead | A review task (another agent or model) on each new PR; the lead keeps only findings that cite the code and hold up, and drops the rest. | new |
| Track comments on PRs; address them, or bring them to you to decide | Comments are events in the PR's home thread; work addresses them, or a card lays out what's asked and the options. | new |
| A repo maintainer agent and Slack bot | A standing task per repo (triage, dependencies, flaky tests), and a bot others can ask. To design later. | later |
| User stories first, for better behaviour tests | Work on a change starts with its user stories, then behaviour tests, then the change. | new |
| Pico knows the best standards and practices for your stack | Standards per stack, given to workers and kept current. | new |
| Long-term goals and incentives per project (lower cost, more reliable) | Project goals that the lead and workers weigh in every choice. | new |
| Track and keep specs of systems you choose | A subject with a living spec, updated as the system changes. | new |
| Unfinished bigger work ("a feature") stays in view with everything linked to it | A thread you keep open; the threads of its PRs and issues are part_of it. | new |

### Proof

| Idea | In the model | Status |
|---|---|---|
| Proof, not only checks: screenshots, videos, recordings, before and after, Playwright runs, all in the app | Evidence kept in the task's folder and shown on the card: new Video and Compare (before and after) formats. | new |
| Require video, screenshot or recording verification | A project policy: which evidence done needs; done without it is flagged, as done without proof is today. | partly built |

### The lead and its agents

| Idea | In the model | Status |
|---|---|---|
| Ask questions before starting when details are missing | A choice or Form card before start_task; a policy says when to ask and when to assume. | new |
| The lead sets goals for agents, checks in and steers them | Tasks carry success criteria; check-ins are triggers; steering is message_task. | new |
| Agent-to-agent communication, through the lead | message_task between runs, relayed and filtered by the lead. | new |
| Agents can start subagents (a swarm), allowed by the lead | Work that splits. | designed |
| Pico decides and manages your agents: which, how much effort, for what | The lead picks agent, model and effort per task, learning from outcomes. | partly built |
| Only specific agents in specific contexts | A context policy. | new |
| Usage caps per kind of work (research, …) | Budgets per task kind; a run stops or asks at its cap. | new |
| Estimate each request's tokens, time and cost | From similar past runs, shown when you hand work off. | new |
| Usage left as "about N requests", not a percentage | From the average use per request, per agent account. | new |
| Jev and other decision models, to spend fewer tokens on decisions | Decision models are an integration kind. Bounded choices (triage, which thread, card kind, which agent) go to one first, and unsure ones go to the lead; which model, per kind of choice, by benchmark. Pico already marks such steps (system1). | partly built |
| Research what Anthropic and other labs advise for agent setups | A research task; what holds up becomes the lead's defaults. | new |
| Sessions are short-lived; workspace and context are kept and handed over | A principle the model already has (short-lived work). | exists |
| Pico learns from interactions | Learned rules, from your answers, edits and outcomes. | partly built |

### The prompt

| Idea | In the model | Status |
|---|---|---|
| A queue of prompts to review, edit and send later, so nothing goes unsaid | Drafts kept by the daemon; send the ones you want. | new |
| Handoff: one prompt across devices; a screenshot on the phone is already attached on the Mac | The draft lives in the daemon and is live on every device, attachments included. | new |
| Voice mode | Talk with Pico: speech in and out. | new |
| Voice recognition as an integration | A speech-to-text kind. | new |

### Slack and email

| Idea | In the model | Status |
|---|---|---|
| Find conversations that may need your input, even untagged | Watched channels, plus relevance: your projects, your people, your promises. | partly built |
| Mark messages and threads read when handled | A chat action, when the card closes. | new |
| Know when you're sick or focusing; reply for you, then bring you back | Pico notices (Focus, calendar, or you say so) and suggests an auto-reply as a card. Once you approve it, Pico itself, by rule and with no agent, answers DMs and mentions while it lasts, once per person, signed "Sent by Pico". When you're back, a card sums up what came in. | new |
| A setting to add "Sent by Pico" to Slack and email messages | Per integration. | new |

### Projects, workspaces and this Mac

| Idea | In the model | Status |
|---|---|---|
| Open links in a chosen browser and profile, per project | Link rules, per project and integration. | new |
| Project pages: history per context, an ideas queue, processed when you say or automatically; for new startups too | A project's page; ideas queued as tasks not started, run by you or by a policy. | new |
| Worktrees set up automatically, better over time; images (devbox, Vagrant) to set up faster | Project setup learned from what fails; prebuilt images. | partly built |
| Parallel workspaces for projects without git (video editing) | Workspace copies (APFS clones) so agents work side by side. | new |
| Keep things clean: disk, leftover sessions, apps only while needed (Docker, Xcode) | Resources (apps, services, simulators) are entities that runs lease; started when needed, stopped when no run holds them. | new |
| Keep working with the lid closed (Insomnia) | Keep the Mac awake while work needs it, and join the iPhone's hotspot when Wi-Fi drops. See Where work runs. | designed |
| Run on many machines and on GitHub Actions; the lead places work by their stats and durability | Places are entities that publish their stats (online, durability, load, what's there, power, network, cost); the lead places each run, and runs move when a place goes away. See Where work runs. | designed |
| Watch connected devices; they make cards too | A devices integration: events, and cards from them. | new |
| Show clearly when an agent is using the computer | An indicator (menu bar, island, a glow) with Stop. | new |
| Report a problem with logs and an example; a PR to fix it | Feedback with logs and the card, handed as a task on Pico's own repo. | partly built |

### Integrations and models

| Idea | In the model | Status |
|---|---|---|
| Rex, T3 Code and Orca | Integrations (planned in design.md). | designed |
| Free agents (opencode, OpenRouter), set up automatically | Agent integrations. | new |
| Local LLMs in Settings, picked by our own benchmarks | Model integrations, benchmarked per kind of work. | new |
| Fast browsers as integrations | A browser kind, for agents. | new |

### Artifacts

| Idea | In the model | Status |
|---|---|---|
| Agents make artifacts: charts, graphs, diagrams, small interactive pages, that any agent can read and write | Artifacts are entities: Markdown with standard fenced blocks (vega-lite, mermaid, csv, Pico's formats) and their data, optionally one sandboxed page. See Artifacts agents make. | designed |
| Shown in the app by default, on the card or opened from it; sharable | An Artifact block on the card, full size in the reader or its own window, a screen on the iPhone. Sharing (a file, a PDF, a teammate's Pico, an integration) is an action you approve. | designed |

### Pico the mascot

| Idea | In the model | Status |
|---|---|---|
| Animated, not one still emotion: running; tired and sweating; rolling; dancing up and down; and more | When the mascot is on, its mood follows what's going on, with variety, smooth changes, and lively motion kept for what needs you. See Pico, alive. | designed |

### What the backlog adds to the model

To fold into the concepts above as each is settled:

- **A task's executor can be a person**: or a bot, not only an agent: handoff and follow-up are the same run.
- **Evidence**: proof as screenshots, videos and before-and-after, with Video and Compare formats, and policies that require it.
- **Threads nest and can stay open**: a feature or initiative is a thread you keep open; its PR threads are part_of it; projects have goals.
- **A working state for cards**: a card stays while the work it started runs, then closes with the result.
- **Closed by Pico**: outcomes Pico gave collect in their own section until you clear them.
- **Prompt drafts are shared**: kept by the daemon, live on every device, queued to send later.
- **Estimates and budgets**: per task and per kind of work, from past runs.
- **Resources and workspaces**: apps and services runs lease, started and stopped by Pico; workspaces for projects without git.
- **Your own state**: focus, sick, away, context: an entity that policies read.
- **A decision model before the lead**: bounded choices go to a decision model (Jev, or another, by benchmark) first.
- **Picos and bots as actors**: a teammate's Pico or a bot can be asked, and handed work, over an agent protocol.
- **Artifacts**: made by any agent, shown in the app, sharable; with Chart, Artifact and Trace formats.

### Settled with you (2026-12-10)

- **Cross-team collaboration**: Picos hand work to teammates' Picos, and know the other Picos and bots (in Slack and elsewhere) and what they can be asked.
- **Replying while you're away**: Pico suggests the auto-reply; once you approve it, Pico runs it by rule, with no agent.
- **"Motivations"**: Notifications: a richer view than Apple's default.
- **The repo maintainer**: Designed later.
- **Agent trace timelines**: From your screenshot: see The trace view.
- **Jev**: Yes, the decision model; other decision models should work too.


## The design chats, reconciled (2026-12-21)

The ideas from Pico's two design chats (the lead agent, 2 December; agent harnesses, 14 December),
held against this document. The first came before Pico Legacy, so most of it was built there or is
decided above. What's here is where the two differ, and what the chats add.

*In Legacy* means the previous app does it (branch `legacy`) and this document never said so, so
the rewrite could have lost it. Ideas marked *(yours)* you raised; the rest Claude suggested, and
being listed doesn't make them agreed.

### Where they differ

| The chats | Here | What stands |
|---|---|---|
| You see and decide on **situations**, with signals under them | Cards ask; threads hold the story | Here. A situation is a thread, a signal an event. |
| A **brief** in four sections: needs you, in progress, done, blocked | The inbox, a line for running work, History | Here. Blocked work is a card when you can unblock it, and the lead's problem when you can't. |
| The lead has a memory file with an index, and **compacts its context** all the time *(yours)* | No long sessions | Here, for the same end: each lead step starts fresh from state built from the log, so there's nothing to compact. The index and the details are projections, not files; the decision log is outcomes and policies. |
| Your answer goes **back to the worker** that asked | An answer starts a new run, with the handover | Here (a permission is the one exception). |
| A decision has **2–3 options** | As many as it really has, each in full | Here. |
| **Monitoring severity** is set by fixed rules, never a model | Triage may go to a decision model | Both: rules come first, and an alert's severity stops there. Decision models get what rules can't settle. |
| **Nothing is sent as you** without approval; perhaps "got it, looking" one day | The same, with an auto-reply while you're away, once you approve it | Here. A narrow auto-send is one more policy, off until you turn it on. |
| **Fully ephemeral**: the model gets no history and finds everything itself *(yours)* | Ephemeral runs, handed what their step needs, with a tool to ask for more | Here. The chat decided nothing, and expected a fully stateless agent to miss what it doesn't know to look for. What it adds is under Context, below. |
| A **build order**, from the store up | One feature at a time | Here. Kept from the chats: the restart test comes with the lead's first version. |

### What they add

**The lead's queue**

| Idea | In the model | Status |
|---|---|---|
| Levels by what something is about: P0 production down, a security problem, or you saying stop; P1 a decision that blocks work, or a direct question; P2 routine reports and ordinary messages; P3 housekeeping | Rules on events, with no model, set the order the lead takes them in. | in Legacy |
| Your own message isn't always first *(yours)* | A production alert goes ahead of a status question, and Pico says so at once: "Handling … first; your message is queued." | in Legacy |
| Waiting things move up, so nothing starves | An event rises a level for every so many minutes it waits. | in Legacy |
| Mark anything urgent | An intent on a card or a request that raises its level. | new |
| A P0 starts an incident run, and the lead stays free | An incident playbook: investigate, read-only; put up the card; keep the thread current. The lead only routes. | new |
| Questions about how things stand never wait behind other work | A read-only step beside the queue answers them from the projections. (Legacy's brief needed no model, but a question in words about Pico's own work waited for the lead.) | partly built |
| The restart test: a fresh lead carries on from what's stored, and nothing else | Stop the hub in the middle of work and start it again; what you see is the same, and the next answer lands. | in Legacy |

**Threads, messages and notifications**

| Idea | In the model | Status |
|---|---|---|
| One problem, many streams *(yours)*: alerts, people asking in a channel and a vendor's outage email are one thing | One thread. Rules find the likely ones (shared entities, close in time, one relies on the other), a decision model or the lead picks, and if none fits it starts its own. | partly built |
| A map of what depends on what | The map Learning keeps of your work and everything it relies on, used for grouping too: that's how a vendor's outage joins your own errors. Kept current from repos and infrastructure code, corrected by you. | new |
| Say it when it changes, not per message | A thread's open note is updated in place, and notifies again only when the understanding, the state or the ask changes. | partly built |
| One reply to everyone who asked *(replies are yours)* | One approval card with a `send_message` per conversation, each shown; drop any before you approve. | new |
| A problem's urgency grows with the people it affects | A thread takes the highest urgency among its cards, raised as more people are affected or ask. | new |
| Messages ranked for you *(yours)*: a direct question, someone blocked, a deadline, how long it's waited | Kept on the message's event, and read by the rules that set the card's urgency. (Legacy looked only at how it reached you: a DM or mention, or a thread or channel.) | partly built |
| What needs nothing from you takes one line ("12 to know about") | Low notes from others gather in one row that opens. | new |
| Notifications by level | P0 at once; P1 soon, those close together as one; P2 and P3 only wait in the inbox. | in Legacy |
| Summaries of summaries lose details | A thread's understanding is rebuilt from its events now and then, not from its last version. | new |

**Context**

| Idea | In the model | Status |
|---|---|---|
| A small core every run gets, whatever its step | The context builder always includes your standing limits ("don't touch production"), what was decided and what was turned down, your corrections, the last thing or two you said word for word, and a list of what else there is to ask for. An agent can't look for a rule it has never heard of. | new |
| Writing back is part of the work | A run isn't done until its handover is, with the options turned down and the corrections you gave; the hub checks it, as it does the report's format. | new |
| Measure what gets missed | Benchmarks count corrections broken again later, and facts that were kept but never looked up: the second says whether to fix the search or the memory. | new |

**Playbooks**

| Idea | In the model | Status |
|---|---|---|
| Try two ways, keep the better | A step run twice, side by side in workspaces of their own; tests or a reviewer pick, and why the other lost is kept. | new |
| A path that always goes the same way becomes code | Learn once, for playbook steps: once its runs agree, a step becomes a script tested on them, and the model does only what varied. | new |

### Already here, and left out

- **Already here.** The combination the harness chat recommends (steps controlled by code, an
  event log as the state, context pushed to each call, a separate checker) is this design:
  playbooks, the log, the context builder and the adversarial reviewer.
- **Not Pico's to choose**: how an agent works inside its run (writing code as its actions, calling
  itself on pieces of a big input). That's the agent's.
- **Left out**: agents with no lead, sharing a board or writing to each other (one lead is the
  point), and tree search (trying two ways covers it).
- **Not imported**: the proposed instructions and scheduled tasks for a Claude project, which you
  never accepted, and the links to your other projects, since this repo is public.
- **To read when the lead and the context builder are built** (as the chats described them, not
  checked since): the Ralph loop ([Thoughtworks](https://www.thoughtworks.com/de-de/radar/techniques/ralph-loop),
  [iannuttall/ralph](https://github.com/iannuttall/ralph), [dabit3/ralph](https://github.com/dabit3/ralph)),
  Anthropic's [memory tool](https://platform.claude.com/docs/en/agents-and-tools/tool-use/memory-tool.md),
  [CoS](https://github.com/grinnan/cos) and [Claude Code's agent teams](https://code.claude.com/docs/en/agent-teams).

## Keep what works

This is not a rewrite from scratch. Most of what Pico does today is right, and much of it came
from your own asks; the model changes where things are kept and how they're named, not what you
get. So:

- **What to keep is already written down.** Every feature is a row in Pico Legacy's `features.md`
  (branch `legacy`; about 250, each marked for the Mac and the iPhone; [features.md](features.md)
  here has what's built of them), and every behaviour you asked for is a
  ticked line in [requests.md](requests.md) (342 so far). Together they're the list of
  behaviours the change must keep, details included: the undo timer starting from the beginning
  each time, "On it." with the task's chip under your request, Return taking the suggested option,
  the draft kept across restarts, asked-twice work said to be running, the inline person picker,
  a Slack DM read as one conversation until it goes quiet.
- **Each behaviour has a test before its area changes.** Before a step touches an area, its rows
  and requests are listed, and each is matched to the test that holds it (Rust, Mac, iPhone unit,
  UI and snapshot tests). Any behaviour without one gets a test first, written against today's
  app and passing there.
- **A step is done when every test still passes.** Tests that check behaviour pass unchanged.
  Tests that only pinned an internal shape (a table, a field name) are rewritten to check the same
  behaviour, and the commit says which and why.
- **The app keeps working at every step.** The apps' API stays compatible while things move: old
  fields are still filled from the new model until both apps read the new one. After each step
  the Mac app is installed for you to use before the next step in the same area.
- **When the model can't express a behaviour, the model changes.** As the stories did above:
  a behaviour is never dropped to make the model tidier. If a step would change something you'd
  notice, it's asked first, never folded in.

## Getting there

One step at a time, each shipped on its own with tests, the iPhone kept in step, and the old
shape kept readable until nothing uses it. Step 0 comes before the rest:

0. **The behaviour inventory.** Match each feature row and ticked request to the test that holds
   it, and list the ones with none. Then write those tests, area by area, ahead of the step that
   changes that area. With it, the budgets: measure today's app against them on a real-size
   store, so every step after can show it kept or improved them.

1. **Outcomes.** Store how each card and decision ended, as an event when it ends; backfill from
   the log once. History and threads stop reading the log. *Small.*
2. **The event log.** New facts go to an append-only log with enough in each to rebuild from;
   telemetry moves to a store of its own and is pruned. From here, each table that becomes a
   projection gets a rebuild test: built again from the log, it equals the table. *Medium.*
3. **Links.** One `links` table; today's link columns become rows (kept as columns too while the
   UI reads them). *Small.*
4. **Threads are stored**, as a projection. Each message, task, card and decision gets its thread
   when it's made (the rules threads use today, applied once); situations become threads; the
   lead's `update_situation` becomes `update_thread`, and it can merge and split. *Medium.*
5. **Entities, from claims.** People, projects, refs and places move from `meta` into entities
   whose fields are resolved from claims. *Medium.*
6. **The patch stream.** Changes by key with a cursor instead of the whole inbox on every change;
   both apps keep a local copy. Needed before the budgets can hold as the store grows. *Medium.*
7. **Blocks.** Cards carry blocks; the Mac and iPhone render them; the old fields are written
   from blocks until both apps read blocks. *Medium.*
8. **One card.** Decisions become choice cards, reply drafts approval cards; options are typed
   actions; one hold for every action. *Large; the biggest change for the apps.*
9. **Watches.** Later, `after`, PR watching and detectors in one engine. *Medium.*
10. **Runs, on places.** Tasks split into task and runs; today's local agents become the first
    place, behind the worker protocol, with nothing you'd notice. *Medium.*
11. **More places.** A second machine, then Actions; placement by stats; the laptop kept awake,
    with the hotspot. *Large.*
12. **Integrations.** The integration interface and kinds; Slack, GitHub, Linear, Claude Code and
    Codex move onto it, each can be turned off, then the first plugin (Discord). *Large.*
13. **The hub on a durable place, and peers.** The hub can move off the laptop; Pico to Pico. *Large.*

The UI moves alongside, each step also on its own:

- **A. Tokens and the gallery.** `tokens.json` for both apps; a gallery page and previews from
  the real components. *Small.* Do first: it's how the rest gets judged.
- **B. `Pill` and the router.** One pill for every entity and key; one way to open any key. *Small
  to medium.* Goes well with step 5.
- **C. `BlockView`.** With step 6. *Medium.*
- **D. `CardView`.** With step 7: one card component per app. *Medium.*
- **E. View models and intents.** Move what's new, request states, filters and holds into the
  hub, one at a time, over the patch stream (step 6); each one deletes code from both apps.
  *Medium, spread out.*
- **F. Settings schemas**, then the extension points (entity kinds, actions, views, settings,
  prompt commands), with the first plugin in step 10. *Medium.*

Steps 1–3 and A are worth doing even if nothing else is, and change nothing you see. After step
4, threads are exact and instant; after step 6, both apps open at once from their own copy. Steps
7–8 with C and D are where most of the simplification lands. The PR and CI slice (GitHub, worked
through) can come right after step 6: it needs entities, actions with holds, live components and
a watch, for one kind of thing.

## Open questions

- **One open note per thread?** "The same card never appears twice" could be a rule: a new note in
  a thread replaces its open note (outcome: replaced); choices and approvals stay separate, since
  each needs its own answer. Proposed: yes; it replaces most card merging with a rule.

- **Does who sent it count?** The chats say urgency is about the subject, not the sender, and then
  put "someone important" at P1. Proposed: the subject sets the level; a direct question from a
  person you've marked important goes up one, and a name alone never makes a P0.
- **What may the lead do alone on day one?** Proposed: read, and work in a workspace of its own.
  Anything others would see (a push, a PR, a message) or that can't be undone asks you first, until
  a policy of yours says otherwise. (Built so for now; not settled.)

- **"Thread" or another word?** Pico's thread is bigger than a Slack thread and can contain
  several. Proposed: keep "thread" (it's what you see), and call Slack's "conversations" inside
  Pico.
- **Does Chat stay?** Settled: no; only a small chat on a card (see Why Pico exists).
- **How strict about events?** Settled by "never lose anything": events are the source of truth,
  and state can be rebuilt as of any moment.
- **Can something belong to two threads?** Proposed: no; one thread, and `about` links for
  "related", so "where is this" always has one answer.
- **Extension pages at all?** A sandboxed web view is the one way extensions could look unlike
  Pico. Proposed: allow it, Mac first, only for full pages, never for cards; revisit after the
  first few plugins show whether standard blocks were enough.
- **How thin can the apps get?** View models from the daemon mean a daemon round trip for some
  things that are instant today (filtering as you type). Proposed: the daemon decides the rules,
  and the apps may filter and sort locally what they already have, by those rules.
