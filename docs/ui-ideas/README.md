# UI ideas

Every idea for how a part of Pico could look, and what became of it. The drawings are in
[catalog.html](catalog.html) (open it in a browser; [refs.html](refs.html) has more for PRs and
issues). This file is the record.

Ideas are weighed by the [user stories](../stories.md): the better idea is the one that makes its
stories faster to understand and act on, with fewer words read and fewer clicks.

**Status:** `built` is what the app does now · `idea` not chosen yet · `picked` chosen, to build ·
`dropped` decided against (say why in Notes).

**To pick:** change an idea's status here, or press *Use this* in the catalog, then *Copy picks*,
and paste the ids to Claude. Several picks in one section are fine if you say how to mix them.

**To add an idea:** check it against [DESIGN.md](../../DESIGN.md) (its layer, its pieces, its colours), then draw it as an `<article class="idea" data-idea="<section>-<letter>">` tile in
its section of `catalog.html` (Pico's own tokens, real size, light and dark), and add its row here
with status `idea`. A new part of the app gets a new section in both. When an idea ships, mark it
`built`, mark what it replaced `dropped` with a line in Notes, and update [ui.md](../ui.md) if it
changes a rule.

## The prompt

_Bottom of the panel · iPhone home._ Where you tell Pico things: chips for links, people and files, the shield for how much work may do alone, + for attachments.

| Id | Idea | What it is | Status |
|---|---|---|---|
| `prompt-a` | Field with tools | One rounded field; + and the shield sit inside it. | built |
| `prompt-b` | Context strip | What you're replying to sits above the field; a few one-tap asks sit under it, picked for the moment. | idea |
| `prompt-c` | Slash commands | Typing / lists what you can do without words, so the shortcuts are findable. | idea |
| `prompt-d` | Listening pill | While you dictate (⌥Space), the field turns into a pill with your voice and the words so far. | idea |

## What you asked

_Over the prompt._ Your last message stays above the prompt while Pico works on it, with what it's doing and the tasks and cards it started.

| Id | Idea | What it is | Status |
|---|---|---|---|
| `request-a` | Message and status | The words, a moving mark with a few words, and chips. | built |
| `request-b` | Step trail | Each step joins a short trail, so you see how far it got and what's next. | idea |
| `request-c` | Bubble thread | Like a chat: you on the right, Pico on the left. Familiar, and leads into Chat. | idea |
| `request-d` | One-line ticker | Your words fold away; one line says what's happening and for how long. | idea |

## How cards are grouped

_The inbox._ Most urgent first, decisions first in each level; grouped by priority, project or type from the display options (⌘G), or not at all. Filters and unread only over it, like Linear's inbox.

| Id | Idea | What it is | Status |
|---|---|---|---|
| `list-a` | Headed groups | Group names in small caps, cards under them. | built (one of the display options; not grouped is the default) |
| `list-b` | Three tabs | Split by what it asks of you, not by urgency; urgency becomes a mark on the card. | idea |
| `list-c` | Urgency edge | No headings: one sorted list, and a coloured edge says how urgent each is. | dropped |
| `list-e` | Linear's inbox | One sorted list with a priority mark on each card (bars, red for urgent); unread only, a filter menu and display options over it. | built |
| `list-d` | Project folders | By project, each folding away; a closed one still says if a decision waits in it. | idea |

## A card, closed

_Each item in the list._ Title and age, then the project and PR chips, then a line of what Pico found.

| Id | Idea | What it is | Status |
|---|---|---|---|
| `card-a` | Three lines | Everything shown, nothing to open for the gist. | built |
| `card-b` | Mail-style row | One line each, like an inbox: twice as many fit; open one for the rest. | idea |
| `card-c` | Next step on the card | The recommended step is a button right on the closed card, so most cards take one click. | idea |
| `card-d` | Kind glyph | A square on the left says what kind of card it is: a reply, a decision, finished work, a check. | idea |
| `card-e` | Unread dot | An accent dot at the card's left edge, like Mail's, instead of the bell. | built |

## A decision's options

_An open decision card._ One option per line, the suggested one first; pros, cons and whether it can be undone open from each.

| Id | Idea | What it is | Status |
|---|---|---|---|
| `decision-a` | Option lines | Reads top to bottom; details open per option. | built |
| `decision-b` | Side by side | Columns you compare across: the same rows (gain, cost, undo) under each. | idea |
| `decision-c` | One big yes | The suggestion is the one button; the rest are quiet, for when you disagree. | idea |
| `decision-d` | Risk scale | Options ordered by how much they change, with a bar for risk, so one-way choices stand out. | idea |

## PRs and issues on a card

_Next to the project._ A flat row of chips, one per PR or issue, with GitHub's icon for its state. The earlier page has seven versions; these are the four strongest. More ways in refs.html.

| Id | Idea | What it is | Status |
|---|---|---|---|
| `refs-a` | Flat chips | Simple, but nothing says which goes with which. | built |
| `refs-b` | Fused pairs | An issue and the PR that closes it share one pill. | idea |
| `refs-c` | Progress strip | The tracking issue, a block per sub-issue (issue, then its PR), and how many are merged. | idea |
| `refs-d` | Tree when open | Titles and structure, for the open card or the reader. | idea |

More in [refs.html](refs.html), drawn on a full card: `refs-sum` Summary chip: one chip counts them by kind, a click lists them under the tracking issue (idea); `refs-lanes` Two lanes: issues left, PRs right, an arrow for "closes" (idea); `refs-stacks` Stacks: overlapping icons per kind, fanned out on hover (idea); `refs-rail` Branch rail: a git-log graph, issues on the trunk and PRs branching off (idea). Every option but the summary chip and stacks needs issue titles, sub-issues and `closingIssuesReferences` from GitHub, which Pico doesn't fetch yet.

## The project chip

_Every card, task and history row._ A tinted pill, Space › project, each project in a colour of its own.

| Id | Idea | What it is | Status |
|---|---|---|---|
| `project-a` | Tinted pill | Easy to spot; takes the most room. | built |
| `project-b` | Dot and name | Just a coloured dot; the space shows on hover. Quieter cards. | idea |
| `project-c` | Monogram | A two-letter square; works well with the mail-style row. | idea |
| `project-d` | Card tint | No chip: the card itself carries the project's colour, its name in the corner. | idea |

## Tasks at work

_Task chips, Tasks list._ A pill per task (t84) with its mark for working, blocked or done; open it for the latest line, the blocker, the proof.

| Id | Idea | What it is | Status |
|---|---|---|---|
| `tasks-a` | Task pill | Name and state in a pill. | built |
| `tasks-b` | Live line | What it's running right now, in a line under its name; you see it isn't stuck. | idea |
| `tasks-c` | Ring and time | A ring per task, filling with its steps; blocked and done read at a glance. | idea |
| `tasks-d` | Board strip | Three short columns: where every task stands, in one look. | idea |

## Facts and checks

_An open card._ One line until opened, Checks ✓ 6 ✗ 1 ›; facts as a small tree.

| Id | Idea | What it is | Status |
|---|---|---|---|
| `checks-a` | Folded line | Takes one line; the reader shows them in full. | built |
| `checks-b` | Tally bar | A segment per check, and the failure named. | idea |
| `checks-c` | Fact grid | Facts as label and value, aligned, instead of a tree. | idea |
| `checks-d` | Corner badge | Only a failure shows, on the closed card's corner; all-green says nothing. | idea |

## A reply drafted for you

_A Slack card._ What they said, then the draft in your voice in a field you can change, then Send (and React ✅ when it's an answer).

| Id | Idea | What it is | Status |
|---|---|---|---|
| `reply-a` | Quote and field | Clear who said what; the draft is plainly editable. | built |
| `reply-b` | Chat bubbles | It looks like the conversation will; the dashed bubble is the draft. | idea |
| `reply-c` | Tone knobs | One-tap rewrites under the draft, instead of typing what to change. | idea |
| `reply-d` | Quick answers | For short asks: a reaction or the draft as one button; the field only if you want it. | idea |

## Taking it back

_After Send or a choice._ The card stays on top, hazed, with who it's to and the seconds left, and a take-back button (⌘Z).

| Id | Idea | What it is | Status |
|---|---|---|---|
| `undo-a` | Hazed card | Stays where the card was. | built |
| `undo-b` | Toast with a fuse | The card leaves at once; a toast at the bottom burns down, like Gmail's. | idea |
| `undo-c` | Draining border | The card's own border drains as the seconds pass. | idea |
| `undo-d` | One line where it was | The card folds into one quiet line ("↩ Sent to Sam · 4 s · Undo ⌘Z"), a fuse under it; the next card right below. | idea |
| `undo-e` | Pill in the inbox bar | Nothing in the list: one accent pill over the inbox with a small countdown ring; several say "2 sending". | idea |
| `undo-f` | In the prompt | A chip at the start of the prompt counts down, where you just acted; ⌘Z or a click takes it back. | idea |

## Later, not needed, done

_A card's actions._ Done on the card; "Later, or not needed" opens a small list: 1 hour, 3 hours, tomorrow at 9, Monday at 9, or not needed with a reason.

| Id | Idea | What it is | Status |
|---|---|---|---|
| `later-a` | Popover list | All choices, one click away. | built |
| `later-b` | Inline chips | Every choice on the card's bottom row; nothing to open. | idea |
| `later-c` | Slide to snooze | A slider through the day and week, saying exactly when it'll be back. | idea |
| `later-d` | Swipe row | The iPhone's swipe, on the Mac with a trackpad swipe too. | idea |

## Usage by the gear

_Panel footer · iPhone gear._ A percentage beside the gear (used or left), a countdown when it's all used; the iPhone has a ring round the gear.

| Id | Idea | What it is | Status |
|---|---|---|---|
| `usage-a` | Number | Exact, small, easy to miss. | built |
| `usage-b` | Ring round the gear | Same as the iPhone, so both look alike. | idea |
| `usage-c` | Two bars | Both windows, so a nearly-full week isn't hidden behind a calm 5-hour number. | idea |
| `usage-d` | Only when it matters | Nothing shows below 80%; above it, a warning line; when out, the reset time and what waits. | idea |

## History

_What you handled._ Cards put away and decisions made, newest first, under each day.

| Id | Idea | What it is | Status |
|---|---|---|---|
| `history-a` | By day | A list, with a heading per day. | built |
| `history-b` | Timeline | A time column and a dot per kind; the day reads like a log. | idea |
| `history-c` | Week strip | How much you handled each day; pick a day for its list. | idea |

## When nothing needs you

_Empty card list._ Pico, the mascot, content (pleased when work has just finished).

| Id | Idea | What it is | Status |
|---|---|---|---|
| `empty-a` | Pico, content | Calm and friendly. | built |
| `empty-b` | Today in numbers | A small wrap-up of the day in place of the empty list. | idea |
| `empty-c` | While it's quiet | Low-priority things Pico could do, offered only when nothing's urgent. | idea |

## Settings

_The gear._ Tabs across the top (Appearance, Slack, Agents, Projects, Usage…), each a list of grouped rows.

| Id | Idea | What it is | Status |
|---|---|---|---|
| `settings-a` | Tabs and rows | Familiar; the tab row gets long. | built |
| `settings-b` | Sidebar | Like macOS System Settings: room for every section, in a wider window. | idea |
| `settings-c` | Search first | A search field over every setting; you type what you want to change. | idea |
| `settings-d` | Ask Pico | Change settings from the prompt; Settings stays as the list to look through. | idea |

## The island

_Beside the Mac's notch._ Closed, it's the notch, with points of light beside it: work running on the left, what needs you on the right; Pico sits on the left if the mascot is on.

| Id | Idea | What it is | Status |
|---|---|---|---|
| `island-a` | Points of light | Barely there, glanceable. | built |
| `island-b` | Counts | Numbers in place of dots. | idea |
| `island-c` | Peek on arrival | When something new needs you, the island drops down for a few seconds with its main button. | idea |

## Notes

- 2026-12-08: catalog started, 68 ideas across 17 parts of the app. Nothing picked yet.
- 2026-12-09: `list-e` (Linear's inbox: priority marks, unread only, filters, display options) and
  `card-e` (the unread dot) built, as asked with Linear's screenshots. `list-c` dropped: the
  priority mark says how urgent each card is, without colour on the card. Not drawn in the
  catalog: the app is the drawing.
