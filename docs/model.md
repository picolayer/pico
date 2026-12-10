# Pico's model, from first principles

**Status: proposal (2026-12-10).** What Pico's concepts should be, what each means, how they
connect, and how to get there from today one step at a time. Nothing here is built yet.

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

The [stories](stories.md) come down to five questions the model must answer fast:
*what needs me* (glance, triage, decide, reply), *what's going on* (check on work), *what happened
with X* (look back), *do this* (hand off), and *why* (ask before deciding).

## The concepts

Thirteen, in four groups. Each is defined by what it means, not by where it shows.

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
a sign-in: anything outside with a state of its own), a **source** (Slack, GitHub: whether
Pico can reach it), an **agent account** (Claude work, Codex: its usage windows), a **context**
(work, personal). Entities are rows with keys, not JSON blobs, so anything can link to them and
threads can list them. "Out of usage" and "Slack is signed out" are entity states, not kinds of
card.

A PR, an issue or an incident is an entity, not a thread: it has its own state, it outlives the
work on it, and many threads can be about it. Each ref has at most one **home thread**: the
thread whose work made it (a task's PR), or the thread its first event started (a review
request). Its later events (merged, a review, a failing check, a comment) go to its home thread.
A mention anywhere else (a Slack message linking it) is an `about` link, which never merges
threads.

**Link**: a typed relation between two keyed things: `from` (a task came from a message, a card
from a run), `answers` (a message answers a card or a message), `about` (a card is about a ref or a
person), `follows` (a task follows from an option on a card), `replaces` (a card replaces an
older one), `closes` (a PR closes an issue). One table, with who made each link and when, so adding a relation is a value, not a
column.

### Work

**Task**: something to get done, handed off: a goal, instructions, where (project, worktree),
in which context, and what it may do alone. It says nothing about which agent runs it.

**Run**: one agent session working on a task: which agent and account, its session id, from
start to end, and its **report** (the format agents end every turn with, kept as it is today).
A task has one or more runs: a retry, a resume after usage ran out, a move to another agent each
add a run, so none overwrites the last. A task's status is its latest run's, and its result is
the latest report's.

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

A card's content is a list of **blocks** (text, facts, checks, a tree, a quote of the message it's
about, a draft, artifacts, refs, a warning), not fifteen optional fields. Each block type has a
plain-text fallback, so an older app, the CLI or a notification can always show it. Decisions
become choice cards; reply drafts become approval cards.

A card is in one of four states: **up** (in the inbox), **held** (you chose or approved; its
action waits out the undo window, and Undo brings it back up), **later** (out of sight until its
trigger fires) and **closed** (with its outcome). Any card can carry a conversation: what you
asked about it and the answers, as messages that `answer` it.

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
shield), learned rules, and answers you gave for a scope (task, thread, always). When a policy
answers a card, the outcome says which.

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

## Outside systems

Every outside system offers some of the same seven things, and each lands on one concept. The
source interface is these seven, each optional, so Slack, GitHub, Better Stack, a coding agent
and a Teams plugin all map the same way, and nothing past intake knows which one it was:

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

Each story in [stories.md](stories.md), and seven more (what came before this card, a PR merging
while its card is up, remind me tomorrow, work asking permission, out of usage, an incident from a
plugin, someone hostile), traced step by step through the concepts, are in the
[Pico Model Map](https://claude.ai/artifact/THd6R2j9fSGaVpMRp8nvjS). They changed the first draft
in seven places, all reflected above:

1. **Seen is an event** (glance, triage): a card is new until you've opened it, on any device.
2. **Sources and agent accounts are entities with a state** (nothing needs me, out of usage).
3. **A card has four states**: up, held, later, closed (decide, remind me tomorrow).
4. **Asking about a card is a conversation on the card**, for any card (ask before deciding).
5. **"Asked twice" is a thread question**: the request joins the thread already on it (hand off).
6. **Policies apply at intake too** (someone hostile).
7. **Separate findings start their own thread** (agent reports).

## Where it grows

Each extension point is an interface with a schema, so a plugin adds to it without changing
Pico's types:

| Extension | Adds | First ones |
|---|---|---|
| **Source** | events and messages in; who people are; conversations to reply in; `send_message` out | Slack (moved onto it), Teams, Discord, Better Stack, GitHub |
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
   the query behind it (Now: open cards; Threads: threads by activity). A layout is an ordered
   list of views (Tabs; Now and Threads). Adding a view, or a layout, is data.
6. **Tokens in one place.** Colours, type sizes, pill heights and radii in one file
   (`tokens.json`), generating `app.css` and `Tokens.swift`.
7. **Settings are a schema.** Each settings page is described (groups, rows, control types,
   values, hints) and both apps draw it with the shared pieces (`Group`, `Row`, `Segmented`,
   `Switch`, `Select`, `Tiles`, `Field`). Pico's own settings use it first.
8. **A gallery of the real components.** A page in the app (Mac) and SwiftUI previews (iPhone)
   that show every component at every density with fixtures, from the real code, and the
   snapshot tests come from the same fixtures. So what you look at to judge a design is what
   ships, which a separate mock-up can't be.

### How extensions are part of it

Extensions **describe**; Pico **draws**. No extension code runs in the apps by default. That
keeps one look, works on the Mac, the iPhone, the CLI and in notifications alike, and keeps
outside code away from your screen. An extension can add:

| Adds | Described as | Shows as |
|---|---|---|
| **Cards** | blocks of the standard types, actions as options | ordinary cards, in the inbox and in threads |
| **Entity kinds** (a Linear issue, a deploy, a Teams user) | kind, name, icon, url pattern, states and their colours | pills, mentions, chips on cards |
| **A source's mark** | icon, how a place is named (`#incidents`, `DM`) | the small mark on cards and messages |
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

## Keep what works

This is not a rewrite from scratch. Most of what Pico does today is right, and much of it came
from your own asks; the model changes where things are kept and how they're named, not what you
get. So:

- **What to keep is already written down.** Every feature is a row in [features.md](features.md)
  (about 250, each marked for the Mac and the iPhone), and every behaviour you asked for is a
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
   changes that area.

1. **Outcomes.** Store how each card and decision ended when it ends; backfill from the log once.
   History and threads stop reading the log. *Small.*
2. **Events and telemetry apart.** New facts go to an `events` table; telemetry stays in the log
   and is pruned. *Small.*
3. **Links.** One `links` table; today's link columns become rows (kept as columns too while the
   UI reads them). *Small.*
4. **Threads are stored.** Each message, task, card and decision gets its thread when it's made
   (the rules threads use today, applied once); situations become threads; the lead's
   `update_situation` becomes `update_thread`, and it can merge and split. *Medium.*
5. **Entities.** People, projects and refs move from `meta` into tables with keys. *Medium.*
6. **Blocks.** Cards carry blocks; the Mac and iPhone render them; the old fields are written
   from blocks until both apps read blocks. *Medium.*
7. **One card.** Decisions become choice cards, reply drafts approval cards; options are typed
   actions; one hold for every action. *Large; the biggest change for the apps.*
8. **Triggers.** Later, `after` and watching become triggers. *Medium.*
9. **Runs.** Tasks split into task + runs. *Medium.*
10. **Sources.** Slack moves onto the source interface, then the first plugin. *Large.*

The UI moves alongside, each step also on its own:

- **A. Tokens and the gallery.** `tokens.json` for both apps; a gallery page and previews from
  the real components. *Small.* Do first: it's how the rest gets judged.
- **B. `Pill` and the router.** One pill for every entity and key; one way to open any key. *Small
  to medium.* Goes well with step 5.
- **C. `BlockView`.** With step 6. *Medium.*
- **D. `CardView`.** With step 7: one card component per app. *Medium.*
- **E. View models and intents.** Move what's new, request states, filters and holds into the
  daemon, one at a time; each one deletes code from both apps. *Medium, spread out.*
- **F. Settings schemas**, then the extension points (entity kinds, actions, views, settings,
  prompt commands), with the first plugin in step 10. *Medium.*

Steps 1–3 and A are worth doing even if nothing else is, and change nothing you see. After step
4, threads are exact and instant. Steps 6–7 with C and D are where most of the simplification
lands.

## Open questions

- **One open note per thread?** "The same card never appears twice" could be a rule: a new note in
  a thread replaces its open note (outcome: replaced); choices and approvals stay separate, since
  each needs its own answer. Proposed: yes; it replaces most card merging with a rule.

- **"Thread" or another word?** Pico's thread is bigger than a Slack thread and can contain
  several. Proposed: keep "thread" (it's what you see), and call Slack's "conversations" inside
  Pico.
- **Does Chat stay?** If every request is a thread, Chat is only your side of the conversation.
  Proposed: keep it as a view, since the prompt and quick answers live there.
- **How strict about events?** Fully rebuildable state (replay the events) makes sync to the
  phone and debugging easier, but costs more now. Proposed: events written with the state change,
  not replayed, and decide on replay later.
- **Can something belong to two threads?** Proposed: no; one thread, and `about` links for
  "related", so "where is this" always has one answer.
- **Extension pages at all?** A sandboxed web view is the one way extensions could look unlike
  Pico. Proposed: allow it, Mac first, only for full pages, never for cards; revisit after the
  first few plugins show whether standard blocks were enough.
- **How thin can the apps get?** View models from the daemon mean a daemon round trip for some
  things that are instant today (filtering as you type). Proposed: the daemon decides the rules,
  and the apps may filter and sort locally what they already have, by those rules.
