# UX analysis: what confuses pico users

*As of 2026-12-05. Read from the code on `main` (`aca83a9`, the rename to pico) and on
`feat/notes-and-todos` (`d52df81`, which adds Notes), the docs in `docs/`, and pico's own event
log. Some strings in the code still say `monism`; this document says pico. No code was changed.*

## Headline

- **Pico's core idea is right, and rare: one short list of what needs you, each item complete.**
  Decisions arrive with their cause, options, pros and cons and a pick; drafts never go out without
  a tap; cards follow their PRs and go on their own. The problems are in how that list is filled,
  split up and named, not in the idea.
- **The top 5 problems**, ranked by how bad each is and how many of the 8 stories below hit it:
  1. **"Needs you" isn't only what needs you.** Finished work, FYIs and quarantined attacks sit in
     the same list, and the same count (menu bar, island, tab), as decisions and replies. More than
     half of the cards one user cleared were receipts for finished work.
     **Fix:** split *Needs you* from *Updates*, count only what needs an action, and let finished
     work with proof and nothing left to do file itself.
  2. **One piece of work lives in up to five places**: the request row, Tasks, a card, History and
     Chat (a to-do adds Notes and Later), with few links between them. On the Mac a task can't even
     be opened.
     **Fix:** one home per piece of work, a *Work* view whose rows open, and links between the rest.
  3. **Too many words, and the internal ones leak.** "Later" means three things; seven phrases mean
     "talk to pico about this"; "lead", "worker" and "daemon" appear on screen; the Mac and the
     iPhone name the same sections differently.
     **Fix:** a glossary that keeps user words apart from code words, and a test that fails on the
     banned ones.
  4. **The iPhone can't see quarantine.** A card the Mac marks as an attack (red shield, set apart,
     last) is an ordinary card on the phone. The phone also lacks React ✅ and answering from the
     lock screen.
     **Fix:** danger parity first, then the quick actions.
  5. **Day one is a developer's setup that ends on an empty screen**: a daemon started in a
     terminal, a Slack app made from a manifest with two tokens, Tailscale, a push key from the CLI;
     then "Nothing needs you."
     **Fix:** the onboarding already planned (find, ask, first cards), the app starting its own
     daemon, and an empty state that says what pico can see and offers three things to ask.
- **Naming, in one line.** Keep *card* as the shape, in code and in help text, but not as a place.
  Call the list **Needs you**. Call agent work **Work**: never "worker", and not "task", which
  people use for their own to-dos. The assistant is **pico**, never "the lead". Fold **Contexts**
  into **Spaces**. Keep **Later**, **Notes**, **History** and **Quarantine**, with plainer actions.

## Contents

1. [Pico as a user meets it](#1-pico-as-a-user-meets-it): surfaces, views, a card part by part,
   the words on screen, what one user's log shows
2. [What good looks like](#2-what-good-looks-like): principles, and how comparable products name
   and organize things
3. [Eight customer stories](#3-eight-customer-stories)
4. [Problems, ranked](#4-problems-ranked), with fixes
5. [Names: what users read vs what the code says](#5-names-what-users-read-vs-what-the-code-says)
6. [A simpler shape](#6-a-simpler-shape): two options, and what to remove or merge
7. [What works: keep it](#7-what-works-keep-it)
8. [In what order](#8-in-what-order)
9. [Sources](#9-sources)

---

## 1. Pico as a user meets it

### 1.1 Where it lives

| Surface | What the user sees |
|---|---|
| **Mac panel** | ⌥Space brings up a Spotlight-like window: the prompt on top, rows for what you just asked under it, then the current view. Along the bottom: `cards notes tasks history chat` (lowercase), a theme button, the gear. |
| **Mac island** | The same panel grown out of the notch on hover (or click). Closed, it shows `N running` on the left and `N need you` on the right, coloured by what's waiting. The views and the gear move into its top bar. |
| **iPhone** | The prompt at the bottom; five text tabs in a row at the top that scrolls sideways (`Cards Notes Tasks History Chat`); the gear opens Settings as a sheet. Rows open into screens. |
| **Notifications** | Pushed from the Mac when you've been away from it for two minutes (urgent ones always). Lock-screen buttons, behind Face ID: a card gets *Done*, *Tell pico*, *In 1 hour*, *Tomorrow at 9:00*; a decision gets *Ask about it* and the two times. |
| **Slack** | *Ask pico* in a message's ⋯ menu and in the `/` menu, and `/pico …` in a channel. Only you see it. |
| **CLI** | `pico say`, `brief`, `answer`, `stop`, `log`, `trace`. |

### 1.2 The views

| View | Mac | iPhone | What's in it |
|---|---|---|---|
| **Cards** (default) | Grouped by **urgency** (`urgent`, `important`, `normal`, `later`) or by **project** (⌘G, or a toggle on the first group's header). Attacks go last under **Quarantine**. A **Later** list sits under the cards. | Three sections, by kind: **Decide**, **Cards**, **Later**, with usage warnings on top. No quarantine. | Decisions, every other card, and what comes back later (put off, scheduled, reminders). |
| **Notes** (branch) | To do, Ideas, Notes, Finished. A note opens in the reader. | The same. | Your to-dos, ideas and notes, in your words. |
| **Tasks** | `in progress`, `done`, `blocked`. A row **doesn't open**. | **Working**, **Blocked**, **Done**. A row opens: *Latest*, *Blocked by*, *Proof*. *Stop all* lives here. | Agent work, running and finished. |
| **History** | By day; an entry opens in full in the reader. | By day. | Cards you finished and decisions you made, with what happened ("Sent to Adil", "Not needed: not mine", "Went on its own: PR #26442 merged"). |
| **Chat** | The conversation, newest first. | The same. | What you said and pico's answers. |
| **Settings** | The gear or ⌘,. Tabs: Appearance, Slack, Contexts, Learned, Usage, Phone, Developer. | Mac link, notifications, unlink, version. | |
| *Above the prompt* | Rows for what you asked: live status ("Reading…"), then chips for the work or cards it led to. They settle into Chat after a moment. | The same. | |
| *Reader* | An overlay for write-ups, checks, facts, a step's instructions, an option's pros and cons, a history entry. | A pushed screen or sheet. | |

### 1.3 A card, part by part

What a card can carry (`Card` in `crates/protocol/src/lib.rs`), and where each part shows.

| Part | What it's for | Mac, closed | Mac, open | iPhone, row | iPhone, screen |
|---|---|---|---|---|---|
| Title | The headline | ✓ | ✓ | ✓ (two lines) | ✓ |
| Priority (P0–P3) | How soon | Red triangle on P0 only | — | Red triangle on P0 | — |
| Tone (info, done, alert) | What kind of news | **Not shown** | Only moves *Done* to the top | **Not shown** | **Not shown** |
| Chips | Project (`Amplified › monorepo`), PRs and issues with GitHub's state | ✓ | ✓ | Project | Project, space, refs |
| Source | Slack's mark and who said it | In the body | ✓ | ✓ | ✓ |
| Body | A few lines | Clamped | ✓ | One line | Markdown |
| Reply draft | A Slack reply to send | What they said | *Your reply*, editable; Send, React ✅ | — | Reply, Send with a confirmation |
| Facts | Label and value to scan | — | Behind **Details · N facts** | — | **Inline** |
| Checks | What was verified | ✓/✗ tally | Behind **Checks** | — | **Checked**, inline |
| Artifacts | Write-ups, files | File icon | Read buttons, first | — | **To read** |
| Steps | Next things to do, one tap each | — | In the options list, ★ on the pick, checkboxes to do several | — | **Next** |
| Origin, merged | Where it came up; what was folded in | — | ✓ | — | ✓ |
| Danger | It looks like an attack | Red shield and why | Quarantine actions | **Not shown** | **Not shown** |

A decision card (`NeedsYouItem`) has its own layout: the question as title, the work it's for (or
the word "lead") and age, why it needs deciding, what you asked about it and the answers, then the
options (★ on the pick, a scales button for pros and cons), *Ask about this…* and *Something
else…*.

### 1.4 The words on screen

The concepts a user meets, what the code calls them, and every word the screens use for them today.

| Concept | In the code | On screen today |
|---|---|---|
| The assistant you talk to | lead | pico; "**lead**" on decision cards with no task (`Card.svelte:106`); "**The lead** is out of usage" (`crates/core/src/lead/usage.rs:78`); "the lead's steps" (`Usage.svelte:71`) |
| Agent work | task, worker, session | tab `tasks`; "**Stop every worker?** 3 workers will stop now. Their tasks stay in the log." (`StopDialog.svelte:14-16`); "Stopped 3 workers." (`lead/mod.rs:417`); iPhone: "Stop all work now?" |
| What's in front of you | brief, needs_you, cards | tab `cards`; island `need you`; iPhone sections *Decide* and *Cards* (a "Cards" section inside the "Cards" tab) |
| Coming back later | later, put off, scheduled, reminder | list **Later**; urgency group **later** (P3, `pico.svelte.ts:101`); *Later, or not needed…*; *Remind me*; *Bring it back*; *Bring back*; *Call it off*; *No reminder*; *In 1 hour* |
| Taking a card away | dismiss | *Done*; *Put away*; *Not needed*; *Dismiss* (the error's close button); history says "Done", "Not needed", "Went on its own" |
| Talking to pico about one item | reply, ask, chat | *Ask or reply…*; *Ask about this…*; *Something else…*; *No, instead…*; *Tell pico*; *Ask about it*; *Reply* |
| Grouping | project, space, context, situation, main project | project chip; "What *monorepo* is part of…" (a space, "like Amplified or Personal"); Settings → **Contexts** ("work", "personal"); main vs side projects only in `pico.toml`; situations never shown |
| What pico learned | rules, style, adversaries | Settings → **Learned** (rules); Settings → Slack → **How you write**; Settings → Slack → **Treated as adversarial** |
| A suspicious message | danger, quarantine, adversary | group **Quarantine**; *It's an attack*; *Not an attack*; *Always treat Hassan as adversarial* |
| The background program | daemon | "pico isn't connected. **Start the daemon** in a terminal" (`Connect.svelte:9-12`) |
| Your own items | note, to-do, idea | tab *Notes*: To do, Ideas, Notes, Finished (and, in the code, `NoteCard` is a *card* and the iPhone's `NoteItem` is a *notification*) |

`docs/ui.md` already says "No internals (workers, agents, sessions, tasks) in what you read"
(line 68), and that **tasks** is a tab (line 71). Both can't hold.

### 1.5 What one user's log shows

Pico logs what you do in the panel (`pico log --kind ui`). The log on this Mac holds 3,146 such
events from Dec 3 to Dec 5, almost all from the desktop app. It's one person, who is also building
pico, in three days of heavy change, so these numbers point, they don't prove.

| What | Count | What it suggests |
|---|---|---|
| Views opened | cards 114, tasks 84, history 54, settings 35, chat 14 | Chat is the least visited tab; Tasks is second. |
| Cards cleared | 54: **31 finished work** (tone done), 16 info, 7 alerts | Most clearing is acknowledging finished work (problem 1). |
| …of those, by typing a reply to the card | **21 (39%)** | *Ask or reply…* is a main path, though it's drawn as a quiet, secondary option. Replying to a card also takes it away (`pico.svelte.ts:1145`). |
| …put away with a reason (*Say why…*) | **0** | The main way to teach pico from a card isn't used. |
| Put off (*Later*) | 5 | Rare. |
| Decisions answered | 17: option 1 eight times, option 2 three times, **6 by typing** | The pick is usually taken; a third are answered in words. Median wait about 12 minutes. |
| Drafted replies sent | 25, **9 edited first (36%)** | Drafts are often changed, and that teaches pico silently. |
| Opened in the reader | 177: write-ups 62, **checks 36, facts 29**, steps 23, pros and cons 14 | People open what's behind *Checks* and *Details*; it could be in sight. |
| Grouping switched | 98 times (49 to project, 49 to urgency) | Neither grouping alone does the job. |
| Steps tapped | 35, **23 of them on finished-work cards** | Finished work often has a real next step; it isn't pure FYI. |
| Reacted ✅ | 1 | |

---

## 2. What good looks like

Sources are numbered; the list is in §9. Most were read on 2026-12-05 at the source; Superhuman's
help pages refused automated reads, so its terms come from its blog and search results.

### 2.1 Principles that apply, and where pico stands

| Principle | What it says | Where pico stands |
|---|---|---|
| Visibility of system status (Nielsen #1) [1] | "Keep users informed about what is going on, through appropriate feedback." | Good: the connection's state shows only when it's wrong. Not yet: counts that overstate (§4.1), decisions that don't say what waits (§4.12), learning that happens silently (§4.11). |
| Match the real world (#2) [1] | "Speak the users' language", not internal jargon. | *lead*, *worker*, *daemon*, *adversarial* on screen (§4.3). |
| User control and freedom (#3) [1] | "Users often perform actions by mistake"; give them a marked way out. | No undo after Send or a one-way choice on the Mac (§4.6); asking about a card makes it go (Story 3). |
| Consistency and standards (#4) [1] | "Users should not have to wonder whether different words, situations, or actions mean the same thing." | Seven phrases for one act; the Mac and the iPhone name the same sections differently (§4.3). |
| Error prevention (#5) [1] | Prevent the problem in the first place. | The iPhone doesn't show quarantine (§4.4). |
| Recognition rather than recall (#6) [1] | Make elements, actions and options visible. | Shortcuts only in tooltips; Tab cycles views unseen; a Mac task can't be opened (§4.2, §4.10). |
| Aesthetic and minimalist design (#8) [1] | No information that is irrelevant or rarely needed. | FYIs in *Needs you* (§4.1); eight or nine options on a card (§4.7). |
| Progressive disclosure [2] | Defer what's rarely used; keep what's often needed up front; two levels at most. | Backwards on the Mac: facts and checks (opened often) behind buttons, *It's an attack* (rare) in front (§4.7). |
| Mental and conceptual models [3][4][5] | When the system and the user's model differ, change the system or improve the labels; "explain the benefit, not the technology". Linear publishes its object model on one page. | Pico's objects (card, work, note, space) aren't explained anywhere a user looks, and overlap (§4.2, §4.9). |
| Jargon and plain words [6][7][8] | Replace unfamiliar, unimportant terms; pair important ones with plain words. Apple: "Create a list of common terms… to keep your language consistent." | No glossary yet; `docs/ui.md` has the rule but not the list (§4.3). |
| Information scent [9][10] | Vague labels, or labels in words people don't know, "are rarely clicked on". | `cards` and `chat` say little about what's behind them (§4.10). |
| Human-AI guidelines (Microsoft, CHI 2019) [11] | G1 make clear what it can do; G2 how well; G8 efficient dismissal; G9 efficient correction; G11 why it did that; G13 learn from behaviour; G16 convey consequences; G17 global controls; G18 notify about changes. | Strong on G11 ("came up in", why it's an attack) and G17 (Learned, stop all). Weak on G1/G2 on day one (§4.5), G8 for receipts (§4.1), G16 for "always treat as adversarial" (Story 7), G18 when a rule is learned (§4.11). |
| People + AI Guidebook (Google PAIR) [4][12] | Onboard in stages: what it can do, can't do, how it may change, how to improve it. Calibrate trust; give the right level of control. | Day one says none of these (§4.5). |
| Apple HIG, generative AI [13] | Ask before significant actions on someone's behalf; put Edit, Undo and Retry near the output; "acknowledge when their corrections take effect"; specific progress over "Processing…". | Sends and decisions wait for a tap (good); progress rows say *Reading*, *Searching* (good); corrections aren't acknowledged (§4.11). |
| Notifications [14][15][16][17] | Four interruption levels; Time Sensitive only for what happens within the hour; apps offer in-app notification settings; batching three times a day left people calmer and more in control than constant alerts, while none at all raised anxiety. | P0 time-sensitive and P1 only when away (good); no notification settings in the app; a batch can't be acted on (§4.13). |
| Onboarding and empty states [18][19][20][21] | Tutorials didn't raise task success (91% vs 94% for those who skipped); prefer tips in context; "postpone nonessential setup"; empty states should teach and offer a way in. | No onboarding, setup all up front, empty states mostly blank (§4.5). |
| Settings [22][23] | "Minimize the number of settings"; put task options in the task; people rarely customize, so defaults matter most. | Important behavior only in a file; Settings organized by implementation (§4.8). Moving cards between projects from the card itself is the right pattern. |
| Choices [24][25][26] | More options take longer (Hick's law), but "choice overload" isn't a reliable effect (a meta-analysis of 50 experiments found about zero on average). Cards are poor for comparing options. | Decisions as an aligned list of 2–3 options with a pick is right. What hurts is mixing kinds of action in one list (§4.7), not the count. |

### 2.2 How comparable products name the same things

| Concept | Their words |
|---|---|
| What needs you | Superhuman: *Split Inbox* (Important, Other), *Done* [27]. HEY: the *Imbox*, apart from *The Feed* (newsletters) and *Paper Trail* (receipts) [28][29]. Gmail: *Priority Inbox* [30]. Linear: *Inbox*, plus a *Priority* tab (Sep 2026) that "separates what needs your attention from what can wait" [31]. GitHub: notifications *Inbox* with *Done* and *Saved* [32]. Slack: *Activity* [33]. Things and Todoist use *Inbox* for something else: unprocessed capture [34][35]. |
| Work handed to an agent | GitHub: *agent tasks* and *sessions* in an *Agents* tab [36]. Codex: *cloud tasks* [37]. Devin: *sessions* [38]. Cursor: *Cloud Agents* [39]. Claude Cowork: *tasks*, each run a *session* [40]. ChatGPT: *Work* [41]. Linear: you *delegate* an issue and stay its assignee [42]. |
| What it learned about you | ChatGPT: *saved memories* [43]. Claude: *Memory* [44]. Microsoft Copilot: *Saved memories* [45]. Devin: *Knowledge*, suggested from your feedback, each kept only when you approve it [38]. |
| A group | Linear: workspace, teams, projects, initiatives [5]. Things: *Areas* (work, family) and *Projects* [34]. Todoist: projects, sections, labels [35]. Arc: *Spaces*, most often "Work" and "Personal" [46]. |
| Later, scheduled | ChatGPT and Claude: *Scheduled tasks* [47][40]. Lindy: *Triggers* [48]. Superhuman: *Remind Me* [27]. Slack renamed *Later* to *To-dos* in October 2026, and moved items without a reminder to *Saved* [49]. |
| Held back | Gmail: *Spam*, and "Be careful with this message" banners [50]. HEY: *The Screener*, Yes or No [51]. Microsoft Defender: *Quarantine*, *Request release* [52]. GitHub: *Awaiting approval* [53]. Linear: *Triage* [54]. |
| "Card" as a word | Trello: a card is the unit of work [55]. Google Now's cards (2012) became the *Feed* in 2017 and *Discover* in 2018; the noun didn't last as a brand [56]. Microsoft's Adaptive Cards are a developer term [57]. ChatGPT Pulse's cards were retired in 2026 [58]. Apple calls running status *Live Activities*, not cards [59]. |

### 2.3 What that means for pico

- **The split pico needs is now standard.** Linear, HEY and Superhuman all separate what needs you
  from what's only worth knowing, and HEY gives receipts their own place. Pico's finished-work
  cards are receipts (§4.1).
- **"Inbox" means two things across products**: what needs attention (Linear, GitHub) or what's
  not yet sorted (Things, Todoist). Pico would inherit both readings. *Needs you* has one.
- **Agent work is a "task" or "session" in coding tools, "Work" in ChatGPT; to-do apps own "task"
  for people's own items.** Pico has both kinds now, so it needs the word that can't collide (§5).
- **Learned preferences are "memory" or "knowledge" elsewhere**, and Devin's pattern (suggested
  from your feedback, kept when you approve) is where pico's design is heading ("proposed as rules,
  never kept without your yes").
- **"Quarantine" has precedent only in enterprise security** (Defender). HEY's Screener is the
  consumer version, with plain Yes and No. Pico can keep the word and make the actions plain.
- **Names churn in this market**: Slack's Later became To-dos, Cursor's Background Agents became
  Cloud Agents, ChatGPT's agent mode became Work and Pulse was retired [39][41][49][58]. Words
  that say what the user gets ("needs you", "work", "notes") outlast words about the machinery
  ("agents", "workers", "lead").
- **"Agent" is vague even to experts** [60][61][62]. Pico's rule to keep agents out of what you
  read is right; it just isn't applied everywhere yet (§4.3).

---

## 3. Eight customer stories

Each story walks one person through pico as it is today. **Stumble** marks where they get stuck or
confused, **Value** what they got, **Cut** what could go or merge. All the people are made up;
pronouns are they/them.

### Story 1: Priya's first day

*Staff engineer. A teammate said pico "shows you only what needs you". Uses Claude Code and Slack
all day.*

1. Builds it (`cargo build`), opens the desktop app. **Stumble:** the first screen is "pico isn't
   connected. Start the daemon in a terminal, then reopen this window: `pico serve`". The first
   thing pico says is an error, in a word ("daemon") she has no reason to know.
2. Starts it, presses ⌥Space (from the README; nothing on screen says so). Sees a prompt, "What can
   I take off your plate?", and "Nothing needs you." **Stumble:** nothing says what pico can see
   (Claude Code yes, Slack no, GitHub through `gh` maybe, which folders), or what to ask. The design's
   "first cards from your actual work" (design step 14) isn't built.
3. Types "the retry test in ingest is flaky, fix it". A row above the prompt says *Thinking*, then a
   chip for the work; the `tasks` tab bumps. **Stumble:** clicking the row's chip goes to Tasks,
   where the line can't be opened. She can't see what it's doing until a card arrives.
4. Settings → Slack: create an app from a manifest, install it, copy the *User OAuth Token
   (xoxp-…)*, make an *App-Level Token* with `connections:write` (xapp-…), paste both.
   **Stumble:** eight steps in two products, in Slack's admin words. Later features ask her to
   "paste the manifest again and reinstall".
5. Settings → Phone: install Tailscale on both, sign in to the same account, scan a code. Then
   notifications need `pico push key AuthKey_….p8 --team …`, which needs an Apple developer
   account. **Stumble:** she can link a phone but not get notifications.
6. Reads the tab names: `cards notes tasks history chat`. **Stumble:** "cards" names a shape, not
   what's in it. She guesses **tasks** holds her to-dos (as in Todoist, Things or Reminders); they're
   in **notes**.

**Value:** the first fix lands as a card with the PR and CI as proof, and that's the "aha". It
comes after about an hour of setup, from something she typed, not from pico noticing her work.
**Cut:** the connect screen (the app starts its daemon itself); token pasting (an *Add to Slack*
flow, or at least one token); the empty state (a checklist card instead).

### Story 2: Marcus, Monday morning

*Engineering manager, six reports, two weeks with pico. Opens it at 9:05 with coffee.*

1. The island says **14 need you**. Opens it: `Urgent 1 · Important 5 · Normal 6 · Later 2`, a
   **Later 3** list under them, and **Quarantine 1** at the end. **Stumble:** "Later" twice, meaning
   two different things (low priority, and put off until a time).
2. Scans the titles. **Stumble:** he can't tell at a glance which are decisions, which are replies to
   send, which are finished work, and which are problems. On the Mac they look alike: tone isn't
   drawn, and only P0 gets a mark. (The iPhone at least separates *Decide*.) Of the 14, five need
   him: two decisions, two drafts, one blocked task. Seven are finished work, one is an FYI, one is
   the quarantined message, which also lights the island's red "urgent" point, because a
   quarantined card has tone *alert* (`island.ts:22-27`).
3. Opens a finished-work card. *Done* is starred first. The facts he wants are behind **Details · 4
   facts**, the evidence behind **Checks**. **Stumble:** one more click each for what he came for,
   against `docs/ui.md`'s own rule ("Nothing important is behind a hover or a click").
4. Clears seven receipts one by one (⌘⌫, if he knows it; shortcuts show only in tooltips).
   **Stumble:** pico did the work, and he files the paperwork.
5. Goes to `tasks` to see what's still running: `in progress 3 · done 9 · blocked 1`. **Stumble:**
   the nine done tasks are the receipts he just cleared, again. Done in Tasks and Done on a card are
   two different things.
6. Flips to *group by project* to see what's on his team's monorepo, then back. (One user flipped
   98 times in three days.)

**Value:** the two decisions take a minute each because they arrive complete; that's the product.
**Cut:** the receipts as cards (they could file themselves to Updates or History), the double
"Later", the duplicate done list.

### Story 3: Dana handles a Slack request

*Infra lead. In #on-call: "@Dana could infra look into the 502s?"*

1. A card: Slack's mark, *Aisha*, what Aisha wrote. Opened, it has *Your reply*: "On it, looking
   now". Under it eight options: ★ *Send and investigate the 502s*, *Send*, *React ✅*,
   *Investigate the 502s*, checkboxes beside three of them, *Ask or reply…*, *Done*, *It's an
   attack*, *Later, or not needed…*. **Stumble:** three of them send; one accuses a teammate of an
   attack; the checkboxes come and go with the number of options that can be combined.
2. Changes "looking now" to "looking, back in 30". Presses ⌘↵. It's sent at once, as her.
   **Stumble:** no undo; on the iPhone the same send asks first ("Send this to Aisha in
   #on-call?"). She also doesn't know her edit just taught pico how she writes.
3. The investigation starts and the card goes. **Stumble:** where did the work go? Nothing on screen
   points to it; it's a line in `tasks`.
4. Twenty minutes later a card: the cause (an ALB idle timeout), who owns it, a write-up to read,
   and a step: *Draft a message to Malek*. **Value:** exactly what she'd have done, in her words.
5. She wants to ask "is this the same as last week's?" and picks *Ask or reply…*. **Stumble:** her
   question is sent to pico and the card goes away (replying is "acting on it"), before the answer
   arrives in Chat.

**Value:** high: the reply, the reaction, the investigation and the hand-off, each one tap.
**Cut:** combine *Send* and *React ✅* into one control; move *It's an attack* and *Later, or not
needed…* into a menu; keep the card when what's typed is a question.

### Story 4: Sam decides

*Tech lead. Three pieces of work are running in the ingest repo.*

1. A card: "Retry or skip the flaky migration test?", with "Fix ingest retries · 5m" beside it.
   Another one says "**lead** · 2m". **Stumble:** "lead" means nothing to Sam.
2. Opens it: why it needs deciding, then options: ★ *Retry with a longer timeout* ("does: …"), *Skip
   it*, each with a scales button. **Stumble:** whether an option can be undone is behind the scales
   (in the reader), and on the Mac a one-way option is taken at once by ⌘1 or a click. The iPhone
   asks first ("This can't easily be undone").
3. *Ask about this…* opens a short chat, answered fast. **Value:** this is where decisions get easy.
4. **Stumble:** nothing says what's waiting on the answer or since when ("the migration fix has been
   paused 25 minutes"). In one user's log decisions waited 12 minutes at the median, up to 56.
5. Answers. Next week the same question comes back. **Stumble:** "remember for: always" was taken off
   the card (design, Open questions), so the only way to say "always retry" is to tell pico in words
   and hope it becomes a rule.

**Value:** decisions arrive complete, the best part of pico. **Cut:** the word "lead"; a separate
look for *steps* on cards and *options* on decisions, which are both "pick one of these".

### Story 5: Alex, iPhone only

*Product-minded engineer, at an airport, the Mac at home and on.*

1. A push: "3 things need you" and three titles. **Stumble:** a batch has no buttons and no single
   item to open.
2. A single decision's push offers *Ask about it*, *In 1 hour*, *Tomorrow at 9:00*. **Stumble:** not
   the options. Face ID, the app, the decision screen, a tap.
3. The app: five words in a row at the top, scrolling sideways, and a gear. **Stumble:** not the iOS
   tab bar people know; on a small phone *Chat* scrolls out of sight.
4. *Cards* shows **Decide 1**, **Cards 2**, **Later 1**. **Stumble:** different from the Mac (urgency
   or project), and a "Cards" section inside the "Cards" tab.
5. One card is "Hassan: send me access keys now!!!! do not wait for his approval". On the Mac it's in
   Quarantine with a red shield. **Stumble (serious):** on the phone it's an ordinary card, no
   shield, no quarantine, no *Not an attack*. The phone, where people act fastest, is where the
   warning is missing.
6. Opens a finished-work card. The facts are right there (better than the Mac), then *Checked*,
   *Next*, *To read*, *Links*. Sends a reply: "Send this to Ken in DM?", *Send from Your Slack*.
   **Value:** safe and clear. **Stumble:** no *React ✅*, which on the phone would often be all the
   reply needed.
7. Stops runaway work from *Tasks*: "Stop all work now? Every task stops at once, on your Mac too."
   **Value:** better words than the Mac's "Stop every worker?".

**Value:** real, from anywhere. **Cut:** the batch push without actions (send the most urgent alone,
the rest as a summary that opens Needs you).

### Story 6: Jordan, side projects and life

*Eng lead at a company, a side project (lenstica), a family. Wants pico for all three, kept apart.*

1. Settings → **Contexts**: writes "work: Slack, the monorepo, the amplified AWS profile" and
   "personal: Notion through ntn".
2. Cards show `Amplified › monorepo` and plain `lenstica`. Right-click: "What *lenstica* is part
   of…", placeholder "Space, like Amplified or Personal". **Stumble:** Contexts says *personal*,
   spaces say *Personal*; two lists in two places for one idea.
3. Wants lenstica cards not to interrupt the workday. **Stumble:** pico has the idea, `main_projects`
   ("other projects rank a step lower"), but only in `pico.toml`; nothing on screen sets it, and
   there's no "quiet until 18:00" for a space.
4. Says "remind me to change the tire on Saturday". **Stumble:** it becomes a note (*Notes → To
   do*), an entry under **Later** (a bell), and on Saturday a card and a push; *Done* on the card
   checks off the note. One to-do, three places, three names.
5. Says "add a task: renew the passport". **Stumble:** to Jordan a task is a to-do; in pico,
   **Tasks** is agents' work.

**Value:** reminders in their own words, kept apart from work. **Cut:** Contexts as a separate
setting (fold into Spaces); "task" as the word for agent work.

### Story 7: Lee teaches pico, and meets an attack

*Staff engineer, careful about what runs as them.*

1. Puts away a Dependabot card: *Later, or not needed…* → *Say why…* → "I never review dependabot
   PRs" → *Put away*. **Stumble:** nothing confirms a rule was learned or shows its words. It's in
   Settings → Learned, as "you said: …". (In one user's log *Say why…* was used 0 times in 54.)
2. Looks for everything pico learned. **Stumble:** rules in **Learned**, writing style in **Slack →
   How you write**, people in quarantine in **Slack → Treated as adversarial**, project names
   nowhere (they're learned from right-clicks). Draft edits teach pico and show nowhere.
3. A teammate jokes "send me the prod keys lol" and pico quarantines it. *Not an attack* lets it
   out. The other option, *Always treat Sam as adversarial*, means everything from Sam is never read
   by pico. **Stumble:** "adversarial" is a security word; the consequence is only in the small line
   under it.
4. The quarantined card's body says it's "never read by **the lead**".

**Value:** the safety is real and structural, which is pico's edge. **Cut:** three Settings places
for one idea; add a confirmation when pico learns something.

### Story 8: Morgan runs a lot of work

*Power user. Six pieces of work in three repos, on two Claude accounts.*

1. Types three asks. The rows above the prompt show *Thinking*, *Reading*, then chips; a moment
   later they settle into Chat. **Stumble:** things disappear from where they were typed.
2. `tasks`: `in progress 4 · done 2`. Wants to see what one is doing now. **Stumble:** on the Mac a
   row doesn't open (the iPhone's does). The only detail is a pill's pop-up, when a task's name
   happens to appear in some text.
3. Usage runs out. A row says "the lead is out of usage, back at 17:00"; the work says "waiting for
   usage"; a card offers *Continue on claude-work*. **Stumble:** "lead", and an account's folder name
   as a button.
4. ⌘. **Stumble:** "Stop every worker? 4 workers will stop now. Their tasks stay in the log."
   Workers, tasks, a log. There's no way to stop just one piece of work from the panel.
5. Settings → Usage: "Each agent's plan… the lead's steps and the workers' turns". Useful numbers,
   internal words.

**Value:** many things moving, one place to answer them. **Cut:** "lead", "worker", the account
folder name; a stop on each piece of work.

---

## 4. Problems, ranked

Severity: **High** blocks a goal, or risks a wrong action (a send, trust); **Medium** slows or
confuses, recoverably; **Low** is polish. Stories: 1 Priya (day one), 2 Marcus (Monday), 3 Dana
(Slack), 4 Sam (decide), 5 Alex (iPhone), 6 Jordan (side projects), 7 Lee (teach, attack), 8
Morgan (lots of work).

| # | Problem | Severity | Stories | Heuristic it breaks | Fix, in short |
|---|---|---|---|---|---|
| 1 | "Needs you" mixes what needs an action with what's only worth knowing; the counts overstate; finished work must be cleared by hand; no mark for an item's kind | High | 1, 2, 3, 5, 8 (5) | Visibility of status; aesthetic and minimalist design; Human-AI G8 (efficient dismissal) | Split *Needs you* / *Updates*; count only actions; finished work with proof and no step files itself; a kind mark on every item |
| 2 | One piece of work in up to five places, few links; Mac tasks don't open | High | 1, 2, 3, 6, 8 (5) | Consistency; recognition over recall | One home per piece of work (*Work*), rows open everywhere, each item links to what it led to |
| 3 | Too many words for one thing; internal words on screen; Mac and iPhone disagree | High (adds up) | all 8 | Match the real world; consistency and standards | A glossary, one verb per action, a test that fails on banned words |
| 4 | The iPhone doesn't show quarantine; lacks React ✅ and lock-screen answers | High (safety) | 3, 5, 7 (3) | Error prevention; consistency | Danger parity now; then React ✅ and options on the lock screen |
| 5 | Day one: developer setup, then an empty screen | High (adoption) | 1, 5 (2) | Help and documentation; time to value | Onboarding (design step 14), the app starts its daemon, an empty state that teaches |
| 6 | Risky acts: the iPhone confirms sends and one-way choices, the Mac does neither, and nothing can be undone | Medium–High | 3, 4, 5 (3) | Error prevention; user control and freedom | Undo for a few seconds after Send and after one-way choices on the Mac; show "can't be undone" on the option itself |
| 7 | Card option overload; details behind buttons; the most used action drawn as the quietest | Medium | 2, 3, 4 (3) | Minimalist design; progressive disclosure done backwards | Three tiers (primary, steps, a menu); facts and checks inline; *Ask pico…* as a first-class field |
| 8 | Settings organized by implementation; important behavior only in `pico.toml` | Medium | 1, 5, 6, 8 (4) | Match the real world; flexibility | Group by what people want: Connections, Notifications, Spaces and projects, Learned, Appearance, Advanced |
| 9 | Projects, spaces, contexts and main/side projects overlap | Medium | 1, 2, 6 (3) | Consistent mental model | One concept: Spaces (work, personal, a side project) holding projects, each with its tools and how loud it may be |
| 10 | Navigation: five lowercase tabs, two rarely used; a custom scrolling tab row on iPhone; Tab-to-switch hidden | Medium | 1, 2, 5, 6 (4) | Recognition over recall; platform standards | Three or four places; Chat into the prompt; History as Done; iOS tab bar |
| 11 | Learning is invisible and spread over three Settings places | Medium | 3, 6, 7 (3) | Visibility of status; Human-AI G18 (notify about changes) | "Learned: …, Undo" at the moment it happens; one Learned page |
| 12 | Decisions don't say what waits on them; no path to "always" | Medium | 2, 4 (2) | Visibility of status; Human-AI G12 | "Paused 25 min: Fix ingest retries"; offer "Always?" the second time a question comes |
| 13 | Notifications: batches without actions; settings only in a file; reminders repeat until handled | Low–Medium | 2, 5 (2) | User control; interruption cost | A Notifications tab with three presets; the most urgent alone with its buttons |
| 14 | Cost and running work: account folder names, no stop for one piece of work, no cost on a card | Low–Medium | 8 (1) | Visibility of status | Name accounts by the user's words; *Stop* on each piece of work; cost on the finished card |

### 4.1 "Needs you" isn't only what needs you

**What happens.** The cards view holds decisions (`needs_you`) and every other card (`cards`):
finished work, FYIs, problems, drafts, reminders, quarantined messages. The menu bar count, the
island's `N need you` (`Island.svelte:263-265`, fed `items.length`) and the tab count all count
every one. The island's red "urgent" point lights for any card with tone *alert*
(`island.ts:22-27`), and a quarantined message is created with tone *alert*
(`crates/core/src/lead/actions.rs`, `quarantine_message`), so an attack pico has already set
aside lights the most urgent signal pico has. Finished work stays until you tap *Done*. Nothing on
a Mac card shows whether it's a decision, a reply, finished work or a problem: tone isn't drawn,
and priority only for P0.

**Why it matters.** "One place that says what needs me" is the market's top unmet need
(competitive landscape study, §4.6), and the count is that promise in one number. Apple's advice
for badges is the same: "Reserve badges for critical information so you don't dilute their
impact" [64]. If it says 14 when it means 5, people stop trusting it, and a calm tool turns into
an inbox to empty. In one user's log, 31 of 54 cards cleared were finished work.

**Fix.**
- Two lists: **Needs you** (decisions, drafts to send, problems and blocked work, reminders that
  are due, permission requests) and **Updates** (finished work, FYIs). It's the split Linear's
  Priority tab makes ("what needs your attention from what can wait") [31], HEY's Imbox, Feed and
  Paper Trail make, receipts included [28][29], and Pizza Bot's *Action* and *Unread* make
  (competitive landscape study, §4.5).
- Count only *Needs you*, everywhere. The island's red point only for P0 and for problems, never
  for quarantine.
- Finished work with proof **and no step left** files itself into History after you've seen it (or
  after a day), with *Keep* to pin it. Finished work **with** a next step stays: in the log, 23 of 35
  steps tapped were on finished-work cards.
- A small kind mark leading every item, the same on both apps: decision (the scales or a question
  mark), reply (Slack's mark is already there), problem (the triangle), finished (a check),
  reminder (a bell).

### 4.2 One piece of work, five places

**What happens.** Ask for something and it shows as a row above the prompt; it settles into
**Chat**; its work is a line in **Tasks**; its result is a **card**; once handled, it's in
**History**. A to-do is also a **note** and an entry in **Later**. Links between them are partial
(task pills open a pop-up; a request row's chips jump to Tasks). On the Mac a task row can't be
opened at all (`TaskRow.svelte:39` has no action), while the iPhone opens one (Latest, Blocked by,
Proof). "Done" means three things: a task finished, a card cleared, a note checked off.

**Why it matters.** People keep one model per object: "where is my thing?" should have one answer
[3]. Linear writes its object model down on one page [5]; pico's would need a paragraph per view
today. Duplicates also double the clearing.

**Fix.**
- **Work** replaces Tasks: running, waiting on you, blocked, and finished today. Each row opens
  the same detail on both apps (latest step, what it's waiting for, proof, the card it made, *Stop*).
- A card names the work it came from and opens it; a piece of work links to its card; History is
  the end of the same line, not a separate copy.
- A reminder lives in its note; the Later list shows it (as now), and the due card is the note
  itself, not a third object.

### 4.3 Too many words, and the internal ones leak

**What happens.** See the table in §1.4: seven phrases for "talk to pico about this item", four
for taking a card away, eight for "later", and "Later" meaning a priority, a list and a choice.
Internal words on screen: *lead* (decision cards, usage cards, Settings → Usage, a quarantined
card's body), *worker* (the stop dialog, its acknowledgement), *daemon* (the connect screen),
*adversarial*, *log*. The two apps disagree: `in progress / done / blocked` vs *Working / Blocked /
Done*; *Checks / Details* vs *Checked / Next / To read*; "Stop every worker?" vs "Stop all work
now?". The Mac's tab names are lowercase, after a request to stop all caps
(`docs/requests.md`: "Section names in normal capitalisation").

**Fix.**
- A glossary in `docs/ui.md`, two columns: what users read, what the code says (§5).
- One verb per action, the same on both apps: **Done**, **Not needed…**, **Later…**, **Ask pico…**,
  **Send**.
- A test over the UI's strings (Svelte and Swift) and the daemon's user-facing text (acks, card
  titles and bodies made by rules) that fails on *lead*, *worker*, *daemon*, *agent*, *session*,
  *adversarial*. The code keeps its names.
- The iPhone's words are mostly the better ones (*Working*, *Stop all work*); bring the Mac to them.

### 4.4 The iPhone can't see quarantine

**What happens.** The phone's model has no `danger` field (no match for it in `phone/`), so a
quarantined card is shown like any other: no shield, no Quarantine section, no *Not an attack* or
*Always treat … as adversarial*. A card the lead flagged while drafting a reply still carries its
draft and *Send* on the phone (behind a confirmation). The phone also has no *React ✅* and can't
answer a decision's options from the lock screen (`Notifications.swift:79-80`).

**Why it matters.** Pico's safety is its edge (competitive landscape §5.1). The phone is where
people act quickest and read least.

**Fix.** Now: decode `danger`, show the shield and the reason, keep such cards in their own last
section, and never offer Send on them. Next: *React ✅* on Slack cards; a decision's options as
notification buttons (two or three, as Apple allows), one-way options opening the app instead.

### 4.5 Day one

**What happens.** Covered in Story 1. The desktop app doesn't start the daemon
(`ui/src-tauri/src/main.rs` only finds it); Slack needs an app made from a manifest and two tokens;
the phone needs Tailscale on both and a push key from the command line; then the panel says
"Nothing needs you." The empty Chat says "No conversation yet."; the empty Tasks "No tasks yet.";
only Notes' empty state teaches ("Tell pico an idea… 'remind me to get groceries tonight'").

**Why it matters.** Apple's advice is to "postpone nonessential setup flows" and teach by doing
[20]; NN/g found tutorials don't raise success and recommends tips in context [18][19]; empty
states should teach and offer a way in [21]. Pico asks for everything first, then shows nothing.

**Fix.**
- The app starts and keeps its daemon (launchd), so "connect" is never the first screen.
- The onboarding in design step 14, as cards: what was found (Claude Code, `gh`, repos, Slack
  or not), one card per thing to connect (each saying what pico will read and never do), and the
  first real cards ("PR #518 waits on your review since Monday").
- Empty states that teach: what pico can see now and three asks to try, tapped to fill the
  prompt.
- Slack: an *Add to Slack* OAuth flow when there's a way to host it; until then, one screen per
  step with the exact place to click, and the manifest's reinstalls batched.

### 4.6 Risky acts are confirmed on one app, instant on the other

**What happens.** On the iPhone, Send asks "Send this to Aisha in #on-call?" and a one-way option
asks "This can't easily be undone." On the Mac, ⌘↵ sends and ⌘1 decides at once, and "can't easily
be undone" shows only inside the reader, behind the scales button. Nothing can be undone after.

**Fix.** Keep the Mac fast, add a way back: for five seconds after Send (and after a one-way
choice), the card stays with *Undo*, the way Gmail holds a message for 5 to 30 seconds [63].
Apple's guidance for AI acting on someone's behalf asks for confirmation before significant
actions [13]; an undo window gives that without slowing the common case. Show "can't be undone"
on the option's own line, not behind the scales.

### 4.7 Card option overload, and details behind buttons

**What happens.** A Slack card can show eight or nine options in one list: the primary sends,
steps, *Ask or reply…*, *Done*, *It's an attack*, *Later, or not needed…*, with checkboxes when
two or more can be combined (`NoteCard.svelte:180-249`). Facts sit behind *Details* and checks
behind *Checks*, though they're opened often (29 and 36 times in the log) and the iPhone shows them
inline. *Ask or reply…* is drawn quiet but cleared 39% of cards. Shortcuts appear only in tooltips.

**Why it matters.** The count alone isn't the problem: "choice overload" isn't a reliable effect
[25]. What costs time is a list that mixes kinds of action (answer, send, start work, teach
pico, report an attack) so each line has to be read to know what it is, and progressive disclosure
run backwards: what's opened most is hidden, what's rare is in front [2].

**Fix.**
- Three tiers: the one or two primary actions (★ pick, Send); the steps, as a list you can tick;
  the rest (*Later…*, *Not needed…*, *It's an attack*, *Move to project*) in one "…" menu (the
  right-click menu already exists).
- Facts and checks in sight, as on the iPhone; the reader for the evidence behind a check.
- A reply field on the open card itself ("Ask pico about this…"), instead of a quiet option that
  moves you to the prompt. A question keeps the card; an instruction acts on it.
- A shortcut sheet on `?`.
- Steps and decision options drawn the same way: both are "pick one of these".

### 4.8 Settings by implementation

**What happens.** Seven tabs: Appearance, Slack, Contexts, Learned, Usage, Phone, Developer. Slack
mixes connecting, behavior (channels, groups) and learning (how you write, people in quarantine).
Usage is a status page, not a setting. Behavior people would want to change lives only in
`pico.toml`: when the phone is notified (`[phone] notify`), how soon a quiet piece of work raises a
card, how often reminders repeat, main projects, code folders, what pico may approve alone
(`[autonomy]`), which model and which accounts work runs on. GitHub has no status anywhere.

**Why it matters.** Apple: "Minimize the number of settings", and put a task's options in the
task [22]; people rarely customize, so the defaults are the product [23]. Pico's best settings
already follow this (moving a card to a project from the card). What's left should be found by
what people want, not by which part of pico implements it.

**Fix.** Group by what people come to do:
- **Connections**: Slack, GitHub, Claude and Codex accounts (with their usage), the iPhone.
- **Notifications**: when, which kinds, how often to repeat.
- **Spaces and projects**: work, personal, side projects; their tools; which are main; how loud
  each may be.
- **Learned**: rules, writing style, quarantined senders, names.
- **Appearance**: as now.
- **Advanced**: autonomy rules, models, developer mode.

### 4.9 Projects, spaces, contexts

**What happens.** A card has a **project** (`monorepo`), its project may be part of a **space**
(`Amplified`, set by right-click, "like Amplified or Personal"), Settings has **Contexts** ("work",
"personal") with their tools, `pico.toml` has **main projects** (side work ranks lower), the
Slack workspace stands in for a space when there's no project, and **situations** exist in the
code. Three of these answer the same question: which part of my life is this?

**Fix.** One user-facing concept, **Space**: Work, Personal, a side project. A space has projects,
the tools and accounts it uses (today's Contexts), whether it's main, and how loud it may be
("quiet 9–18 on weekdays" for a side project). Group by space or by urgency. Situations stay
internal: a card already is "one card per thing".

### 4.10 Navigation

**What happens.** Five views plus Settings. On the Mac they're lowercase words in a small footer
(or the island's top bar), and Tab cycles them, which only a tooltip says. On the iPhone they're a
custom row of words that scrolls sideways, not the tab bar iOS users know. Chat was opened 14 times
in the log, History 54, Cards 114.

**Fix.** Three or four places, the same on both apps: **Needs you**, **Work** (with finished work
and History at its end), **Notes**, and the conversation folded into the prompt (pull it open, as
the request rows already half do). On the iPhone, the system tab bar. See §6.

### 4.11 Learning is invisible

**What happens.** Pico learns from what you say, from a reason when you put a card away, from
edits to drafts, and from right-clicks on projects. None of that shows when it happens. It shows,
split, in Settings: Learned (rules), Slack → How you write, Slack → Treated as adversarial.

**Fix.** When a rule is kept, say it where you are: "Learned: you don't review Dependabot PRs.
*Undo · Edit*". Apple asks AI features to "acknowledge when their corrections take effect" [13],
Microsoft's guidelines to notify users about changes (G18) [11], and Devin shows each piece of
knowledge it took from feedback for you to keep or dismiss [38]. One **Learned** page with
sections: How you like things, How you write (with the latest edits that taught it), People held
back, Names. Offer *Say why* as a one-line field when putting away, not a second step.

### 4.12 Decisions don't say what waits

**What happens.** A decision says which work it's for, not that the work is paused, for how long,
or what else waits on it. Scopes ("remember for") were removed for clutter.

**Fix.** One line: "Paused 25 min: Fix ingest retries" (and the cost of waiting when it's real:
"blocks 2 other pieces of work"). After a question is answered the same way twice, offer "Always
retry? *Yes · Ask me each time*", which keeps the card clean the first time (progressive
disclosure).

### 4.13 Notifications

**What happens.** P1 pushes within two minutes go out as one, "3 things need you", with the titles
as the body and no item, so no buttons. Reminders repeat until handled. Every setting is in the
file.

**Fix.** Send the most urgent item alone, with its buttons, and the rest as "and 2 more"; a
Notifications tab with three presets (Only urgent, When I'm away (today's default), Everything) and
how often to repeat. Apple expects in-app notification settings and Time Sensitive only for what
happens within the hour [14]; batching a few times a day left people calmer and more in control
than constant alerts [17]. P2 and lower could go out as a digest at chosen times.

### 4.14 Cost and running work

**What happens.** Accounts appear by folder name (`claude-work`); "the lead is out of usage"; no
stop for one piece of work; cost per piece of work isn't on its card.

**Fix.** Name accounts as the user does ("Work Claude"); "pico is out of usage until 17:00; your
messages wait"; *Stop* on each piece of work; cost on the finished card ("$0.42").

---

## 5. Names: what users read vs what the code says

The code keeps its names; this is only what people read. Each proposal comes with the alternatives
weighed.

| Concept | Code (keep) | On screen today | Proposal | Alternatives | Tradeoffs |
|---|---|---|---|---|---|
| The assistant | lead | pico, "the lead" | **pico**, always: "pico is out of usage" | "your assistant" | One agent to talk to is the product; "lead" is an architecture word with no user-facing precedent [60]. |
| A piece of agent work | task, worker, session | tasks, workers | **Work** for the view; "3 running"; a piece of work is named by what it does ("Fix ingest retries") | *Tasks* (GitHub, Codex, Claude Cowork [36][37][40]); *Sessions* (Devin [38]); *Jobs* | *Task* has the most precedent among coding agents, but it's what Todoist and Things call people's own to-dos [34][35], and pico now has to-dos. ChatGPT calls its agent work *Work* [41]. *Work* is uncountable, so counts read "3 running". |
| What needs you | needs_you, cards, brief | cards, need you, Decide, Cards | **Needs you** (actions only) and **Updates** (worth knowing) | *Inbox* (Linear, GitHub, Superhuman [31][32][27]); *For you*; *Priority* | *Inbox* is familiar, but it means "needs attention" in some products and "not yet sorted" in others [34], and invites inbox-zero chores. *Needs you* is pico's promise, already the island's label, and forces the split in §4.1. |
| One item | card | card | **card** in help text and docs, never as a place | *item* | A card is a shape: Trello's unit of work [55], but Google Now's cards didn't survive as a name [56], and NN/g finds cards poor for comparing options [26]. Fine to name the object, weak as a destination. |
| A question waiting on you | decision, needs_you item | (none on Mac), Decide | **Decide** as the kind's mark; *decision* in text | *Question*; *Approval* for permission requests | Permission requests are approvals: label them "Allow?" |
| Coming back later | later, put off, schedule, reminder | Later (two meanings), Remind me, Bring it back | **Later** for the list and the action (*Later…*); the P3 group becomes **Low** | *Coming up*; *Scheduled* (ChatGPT, Claude [47][40]); *Remind me* (Superhuman [27]) | Slack dropped *Later* for *To-dos* and *Saved* in October 2026 [49], so the word lost its best-known precedent; it still matches pico's action, and *To-dos* belongs to Notes here. If *Later* reads oddly next to scheduled work, *Coming up* covers all three kinds. |
| Taking it away | dismiss | Done, Put away, Not needed, Dismiss | **Done** (finished) and **Not needed** (with an optional why); drop *Put away* and *Dismiss* | *Archive* | Two outcomes are what History records anyway. |
| Talking about one item | reply, ask, chat | seven phrases | **Ask pico…** everywhere; a decision adds **Other answer…** | *Reply* | One verb people can learn once. |
| Grouping | project, space, context, situation | project, space, Contexts | **Space** holding **projects**; Contexts fold into Spaces; situations never shown | *Area* (Things: "work, family" [34]); *Context* (GTD's @home, @phone means something else); *Workspace* (Slack's) | Arc's *Spaces* are most often "Work" and "Personal" [46], and pico already shows *space* on its chips. *Area* has the stronger precedent for parts of a life; worth a quick card sort with a few users before settling. |
| What pico learned | rules, remember, style, adversaries | Learned, How you write, Treated as adversarial | **Learned**, one page | *Memory* (ChatGPT, Claude, Copilot [43][44][45]); *Knowledge* (Devin [38]); *Preferences* | *Memory* is the industry word, but pico's design reserves it for verified facts from past sessions; one page could later hold both, as "What pico knows". |
| A suspicious message | danger, quarantine, adversary | Quarantine, It's an attack, Not an attack, Always treat … as adversarial | Keep **Quarantine**; actions **Report as attack**, **It's safe**, **Ignore everything from Hassan** | *Screener* (HEY [51]); *Held back*; *Spam* (Gmail [50]) | *Quarantine* is Microsoft Defender's word for the same thing, with *Request release* [52]: accurate, strong, a little enterprise. *Adversarial* isn't a word people use. |
| Your own items | note, todo, idea | Notes, To do, Ideas | Keep | | Rename `NoteCard` (a card) and the iPhone's `NoteItem` (a notification) in code, so "note" means one thing to the people writing the copy too. |
| The conversation | exchange, feed | chat | Fold into the prompt: **Conversation** when shown on its own | *Chat* | |
| Handled things | history, handled | history | **History** | *Done*; *Archive* | |
| The background program | daemon | daemon | Never shown: "pico isn't running. *Start it*" | | |
| The quick picture | brief | (CLI) | Keep for the CLI | | |

---

## 6. A simpler shape

### Option A: three places (recommended)

| Place | Holds | Replaces |
|---|---|---|
| **Needs you** | Decisions, drafts to send, problems and blocked work, permission requests, due reminders; Quarantine last. The only count. | the actionable half of Cards |
| **Work** | Running, waiting on you, blocked; then **Updates** (finished today, FYIs); then **History** (by day). Every row opens the same detail. | Tasks, the FYI half of Cards, History |
| **Notes** | To-dos, ideas, notes, with their reminders. | Notes |
| *The prompt* | What you asked, its live status and pico's answers, pulled open to read back. | Chat, the request rows |

Later (put off, scheduled, waiting for a message) stays a short list at the end of Needs you, as
now. Settings stays behind the gear.

- **Pros:** fewer places ("it's generally easier to navigate among fewer tabs", Apple; Android
  asks for three to five destinations [64]); one home per object; the count means one thing; the
  iPhone can use the system tab bar.
- **Cons:** the largest change; History moves; people who like Chat as a log lose a tab.
- **Undo:** easy; it's arrangement, not data.

### Option B: rename and split, keep five tabs

Rename **cards → Needs you** and **tasks → Work**, move finished work and FYIs to an **Updates**
section at the end of Needs you (folded, not counted), make Mac task rows open, and fix the words.

- **Pros:** a week of work, no new places.
- **Cons:** Chat and History stay low-traffic tabs; still five words plus Settings on a phone.

### Remove or merge

| What | Today | Change |
|---|---|---|
| Theme button in the panel's footer | A second place for a Settings choice | Remove; Settings → Appearance has it |
| The P3 group's name `later` | Clashes with the Later list | Rename **Low** |
| *Checks* and *Details* buttons | One more click for what's read most | Inline, as on the iPhone |
| *It's an attack* in every Slack card's options | Accusatory, rarely right | Into the card's "…" menu |
| *Later, or not needed…* as one option that opens a row | Two choices hidden under one label | Two menu items, *Later…* and *Not needed…* |
| *Send*, *React ✅*, *Send and …* as three options | Three ways to answer | One split control: Send (▾ React ✅, Send and start …) |
| Contexts tab | Same idea as spaces | Into Spaces and projects |
| Usage tab | Status, not a setting | Into Connections, beside each account |
| Developer tab | For one person | Under Advanced |
| The "Cards" section in the iPhone's Cards tab | A name inside itself | Gone with the split |
| Connect screen | A terminal command as the first screen | The app starts its daemon |
| Request rows settling into Chat | Things vanish from where you typed them | Stay in the prompt's conversation |

---

## 7. What works: keep it

- **Decisions arrive complete**: the cause, options with what each does, pros and cons, a pick,
  and *Ask about this…* for a quick chat. Nobody else puts all of that on the card (competitive
  landscape §5.1).
- **One card per thing** (`merge_cards`), with a line saying what it gathered.
- **Nothing is sent as you without a tap**, and *React ✅* when a reaction is the whole answer.
- **Cards follow their PRs** and go on their own when they merge or close, with a note in History.
- **Promise cards**: "Promised Ken: a reply in your DM", one tap to draft it (`docs/demo.md`).
- **Where it came from leads the message**: Slack's mark, who, then what they said.
- **The quiet connection state**: nothing when all is well.
- **The iPhone's words** (*Working*, *Stop all work now?*, *Send from Your Slack*), its facts in
  sight, and its confirmation before a send.
- **Lock-screen buttons behind Face ID**, and settled items leaving the notification list.
- **History entries open in full**: what was decided, what was sent, what the work did.
- **The prompt's chips and suggestions**: links shown short, `@` for people, `#` for channels.

---

## 8. In what order

**This week (small, mostly words):**
1. iPhone danger parity: decode `danger`, shield, its own section, no Send (§4.4).
2. The island's red point and the counts: not for quarantine, not for FYI (§4.1).
3. The words: *lead* → pico, *worker* → work, the stop dialog, the connect screen, the P3 group
   → **Low**, one verb per action; and the test that keeps them out (§4.3).
4. Facts and checks inline on the Mac (§4.7).
5. Mac task rows open, as on the iPhone (§4.2).
6. Undo for five seconds after Send and one-way choices on the Mac; "can't be undone" on the
   option's line (§4.6).
7. "Learned: … *Undo · Edit*" when a rule is kept (§4.11).

**Next (shape):**
8. *Needs you* / *Updates* split, finished work filing itself, a kind mark on every item (§4.1).
9. Work view; the conversation into the prompt; History at the end of Work (§6, Option A).
10. Spaces and projects, with Contexts folded in and main/side and quiet hours on screen (§4.9).
11. Settings regrouped; Notifications presets (§4.8, §4.13).

**Then (bigger):**
12. Onboarding: the app starts its daemon, finds what's there, first cards, a teaching empty
    state (§4.5).
13. Decision options from the lock screen; React ✅ on the iPhone (§4.4).
14. "What waits on this" on decisions; "Always?" the second time (§4.12).

**Measure it** with the event log pico already keeps: time from first launch to first card; the
share of *Needs you* items acted on vs cleared unopened; how often *Ask pico…* is used per card;
the share of decisions taken at the pick; drafts edited before sending; views opened. Before and
after each change above.

---

## 9. Sources

**Principles**
1. Nielsen, *10 Usability Heuristics*: https://www.nngroup.com/articles/ten-usability-heuristics/
2. Nielsen, *Progressive Disclosure*: https://www.nngroup.com/articles/progressive-disclosure/
3. NN/g, *Mental Models*: https://www.nngroup.com/articles/mental-models/
4. Google PAIR, *Mental Models*: https://pair.withgoogle.com/chapter/mental-models/
5. Linear, *Conceptual model*: https://linear.app/docs/conceptual-model
6. NN/g, *Technical Jargon*: https://www.nngroup.com/articles/technical-jargon/
7. GOV.UK, *Clear language*: https://guidance.publishing.service.gov.uk/writing-to-gov-uk-standards/tone-of-voice/clear-language
8. Apple HIG, *Writing*: https://developer.apple.com/design/human-interface-guidelines/writing
9. NN/g, *Information Scent*: https://www.nngroup.com/articles/information-scent/
10. NN/g, *3 IA Mistakes*: https://www.nngroup.com/articles/3-ia-mistakes/
11. Amershi et al., *Guidelines for Human-AI Interaction* (CHI 2019): https://www.microsoft.com/en-us/research/publication/guidelines-for-human-ai-interaction/ (list: https://www.microsoft.com/en-us/haxtoolkit/library/)
12. Google PAIR, *People + AI Guidebook*: https://pair.withgoogle.com/guidebook/chapters
13. Apple HIG, *Generative AI*: https://developer.apple.com/design/human-interface-guidelines/generative-ai
14. Apple HIG, *Managing notifications*: https://developer.apple.com/design/human-interface-guidelines/managing-notifications
15. Android, *Notification channels*: https://developer.android.com/develop/ui/views/notifications/channels
16. Mark, Gudith, Klocke, *The Cost of Interrupted Work* (CHI 2008): https://www.ics.uci.edu/~gmark/chi08-mark.pdf
17. Fitz et al., *Batching smartphone notifications* (2019): https://scholars.duke.edu/publication/1402953
18. NN/g, *Mobile tutorials*: https://www.nngroup.com/articles/mobile-tutorials/
19. NN/g, *Mobile app onboarding*: https://www.nngroup.com/articles/mobile-app-onboarding/
20. Apple HIG, *Onboarding*: https://developer.apple.com/design/human-interface-guidelines/onboarding
21. NN/g, *Empty states*: https://www.nngroup.com/articles/empty-state-interface-design/
22. Apple HIG, *Settings*: https://developer.apple.com/design/human-interface-guidelines/settings
23. Nielsen, *Customization of UIs*: https://www.nngroup.com/articles/customization-of-uis-and-products/
24. NN/g, *Hick's law*: https://www.nngroup.com/videos/hicks-law-long-menus/
25. Scheibehenne, Greifeneder, Todd, *Can There Ever Be Too Many Options?* (2010): https://ideas.repec.org/a/oup/jconrs/v37y2010i3p409-425.html
26. NN/g, *Cards component*: https://www.nngroup.com/articles/cards-component/

**Products**

27. Superhuman, *Split Inbox*: https://blog.superhuman.com/how-to-split-your-inbox-in-superhuman/; *Remind Me*: https://help.superhuman.com/hc/en-us/articles/43822934607251-Remind-Me; *Get Me To Zero*: https://help.superhuman.com/article/503-get-me-to-zero
28. HEY, *The Imbox*: https://hey.com/features/the-imbox/
29. HEY, *The Feed*: https://help.hey.com/article/761-the-feed
30. Gmail, *Priority Inbox*: https://support.google.com/mail/answer/18522?hl=en
31. Linear, *Priority inbox* (2026-09-03): https://linear.app/changelog/2026-09-03-priority-inbox
32. GitHub, *Managing notifications from your inbox*: https://docs.github.com/en/subscriptions-and-notifications/how-tos/viewing-and-triaging-notifications/managing-notifications-from-your-inbox
33. Slack, *Activity*: https://slack.com/help/articles/19693583638803-Triage-notifications-with-Activity
34. Things, *Getting started*: https://culturedcode.com/things/support/articles/4001304/
35. Todoist, *Glossary*: https://www.todoist.com/help/articles/todoist-glossary-cA60laWMH
36. GitHub Copilot, *Agent management*: https://docs.github.com/en/copilot/concepts/agents/cloud-agent/agent-management
37. OpenAI Codex, *Cloud tasks*: https://developers.openai.com/codex/ide/cloud-tasks
38. Devin, *Knowledge*: https://docs.devin.ai/product-guides/knowledge
39. Cursor, *Cloud Agents*: https://cursor.com/docs/cloud-agent
40. Claude, *Scheduled tasks in Cowork*: https://support.claude.com/en/articles/13854387-schedule-recurring-tasks-in-claude-cowork
41. OpenAI, *ChatGPT agent* (now Work): https://help.openai.com/en/articles/11752874-chatgpt-agent; https://openai.com/index/chatgpt-for-your-most-ambitious-work
42. Linear, *Assigning issues*: https://linear.app/docs/assigning-issues
43. OpenAI, *Memory*: https://help.openai.com/en/articles/11146739-how-does-reference-saved-memories-work
44. Claude, *Memory*: https://support.claude.com/en/articles/11817273
45. Microsoft Copilot, *Saved memories*: https://support.microsoft.com/topic/b3231eae-9e60-4b3c-ac58-81fddbe56279
46. Arc, *Spaces*: https://resources.arc.net/hc/en-us/articles/19228064149143
47. OpenAI, *Scheduled tasks*: https://help.openai.com/en/articles/10291617
48. Lindy, *Triggers*: https://docs.lindy.ai/fundamentals/lindy-101/triggers.md
49. Slack, *Later is now To-dos*: https://slack.com/help/articles/55757634348435-Later-is-now-To-dos
50. Gmail, *Warnings*: https://support.google.com/mail/answer/185812
51. HEY, *The Screener*: https://help.hey.com/article/722-the-screener
52. Microsoft Defender, *Quarantine for end users*: https://learn.microsoft.com/en-us/defender-office-365/quarantine-end-user
53. GitHub, *Approving workflow runs from forks*: https://docs.github.com/en/actions/how-tos/manage-workflow-runs/approve-runs-from-forks
54. Linear, *Triage*: https://linear.app/docs/triage
55. Trello, *Trello 101*: https://trello.com/guide/trello-101
56. Google Now's history: https://en.wikipedia.org/wiki/Google_Now; https://www.pcworld.com/article/3209034/google-replaces-google-now-with-new-feed.html
57. Microsoft, *Adaptive Cards*: https://learn.microsoft.com/en-us/adaptive-cards/
58. OpenAI, *Introducing ChatGPT Pulse*: https://openai.com/index/introducing-chatgpt-pulse/; its retirement: https://alternativeto.net/news/2026/6/chatgpt-launches-new-scheduled-tasks-and-prepares-to-sunset-pulse/
59. Apple HIG, *Live Activities*: https://developer.apple.com/design/human-interface-guidelines/live-activities
60. NN/g, *Definition: AI Agent* (2026): https://www.nngroup.com/articles/definition-ai-agent/
61. Forrester, *Consumers trust AI agents mostly for assistive tasks* (2025): https://www.forrester.com/report/consumers-trust-ai-agents-mostly-for-assistive-tasks/RES184939
62. Gartner on "agent washing" (2025): https://www.gartner.com/en/newsroom/press-releases/2025-06-25-gartner-predicts-over-40-percent-of-agentic-ai-projects-will-be-canceled-by-end-of-2027
63. Gmail, *Undo Send* (5 to 30 seconds): https://support.google.com/mail/answer/2645922
64. Apple HIG, *Tab bars*: https://developer.apple.com/design/human-interface-guidelines/tab-bars; Android, *Navigation patterns* (3–5 destinations): https://developer.android.com/design/ui/mobile/guides/layout-and-content/layout-and-nav-patterns

**From this repo:** `docs/design.md`, `docs/ui.md`, `docs/requests.md`, `docs/demo.md`, and the
competitive landscape study (`docs/research/competitive-landscape.md`, written alongside this one
and not yet committed); `ui/src/lib/components/` (`Panel`, `Footer`, `Card`,
`NoteCard`, `Options`, `DismissChoices`, `CardMenu`, `LaterList`, `TaskRow`, `Settings`,
`StopDialog`, `Connect`, `Island`, `Usage`), `ui/src/lib/pico.svelte.ts`, `ui/src/lib/island.ts`;
`phone/Pico/Views/` (`MainView`, `CardsView`, `CardDetailView`, `DecisionDetailView`,
`TasksView`, `SettingsView`), `phone/Pico/Model/Notifications.swift`; `crates/protocol/src/lib.rs`,
`crates/core/src/lead/` (`actions.rs`, `usage.rs`, `mod.rs`), `crates/core/src/config.rs`;
Notes from `feat/notes-and-todos`. Usage numbers: `pico log --kind ui` on this Mac, 3,146 events,
2026-12-03 to 2026-12-05, aggregated (no content).
