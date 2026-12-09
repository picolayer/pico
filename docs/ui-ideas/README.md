# UI Lab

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

## Undo

_After Send, a choice, or a message to Pico._ Nothing leaves at once: for a few seconds anything you send can be taken back (⌘Z). Two sub-categories: a card you answer, and the prompt.

### Card decisions

_You send a card's reply or answer a decision._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `undo-a` | Hazed card | Stays where the card was. | replaced by undo-d |
| `undo-b` | Toast with a fuse | The card leaves at once; a toast at the bottom burns down, like Gmail's. | idea |
| `undo-c` | Draining border | The card's own border drains as the seconds pass. | idea |
| `undo-d` | One line where it was | The card folds into one quiet line ("↩ Sent to Sam · 4 s · Undo ⌘Z", or "↩ Chose Retry it · 4 s · Undo ⌘Z"), a thin fuse draining under it; the next card right below. | built |
| `undo-e` | Pill in the inbox bar | Nothing in the list: one accent pill over the inbox with a small countdown ring; several say "2 sending". | idea |

### Sending from the prompt

_You send something to Pico from the prompt; it waits a few seconds._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `undo-f` | Chip in the prompt | A chip at the start of the prompt ("↩ Sent · 4 s") counts down; clicking it or ⌘Z brings the text back into the prompt. | built |
| `undo-g` | Waits in "What you asked" | Your words show over the prompt, faded, with "Sending in 4 s · Undo ⌘Z" and a fuse; the prompt is free at once. | idea |
| `undo-h` | Held in the field | The text stays in the field, dimmed; the send button becomes a ring counting down; click it or ⌘Z to edit again. | idea |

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
| `island-d` | Pico beside the notch | The mascot on: Pico in its pose on the left (at work, wide-eyed when needed, pleased when done, asleep when Pico isn't running), the counts and points as in A. | built |

## Pico on the iPhone's lock screen

_Live Activity · Dynamic Island._ While work runs or something needs you: Pico and a count in the Dynamic Island (compact), Pico alone when another app shares it (minimal), Pico and a line when held (expanded) and on the lock screen ("17 need you"). The count takes the colour of what's most pressing.

| Id | Idea | What it is | Status |
|---|---|---|---|
| `live-a` | Compact, minimal, lock screen | As above; nothing while nothing's going on; Pico asleep, "zz" and "Mac disconnected" when the Mac's Pico stops or goes quiet for 15 minutes. | built |
| `live-b` | Stays while linked | The activity stays while the Mac is linked (a quiet point says it's there); when it isn't, a sleepy Pico says "Mac disconnected" and when it was last seen. | idea |

## Every other part (drawn as it is today)

Added 2026-12-09 so every element of the app is in the lab, each with today's version; alternatives to come.

### Chips and files in the prompt

_In the prompt._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `chips-a` | Inline chips, file pills | PR, person, page, channel and file chips inline; attached files as pills under the line, with sending and failed states. | built |

### The + menu

_The + in the prompt._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `plus-a` | Menu with hints | Add files, Screenshot, Record the screen, Dictate (⌥Space), each with its shortcut hint. | built |

### What work may do

_The shield in the prompt._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `access-a` | Four levels | Ask for approval, Accept edits, Approve for me, Full access (yellow), each with a line saying what it means. | built |

### Suggestions as you type

_Under the prompt._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `suggest-a` | Inline picker | @, # and paths list matches; ↑↓ and Tab make a chip. | built |

### What Pico is doing

_Under your request._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `status-a` | Mark and words | A moving mark, a few words and a dim detail (paths cut to their end); queued and failed lines. | built |

### Stop all work

_⌘. · Tasks on iPhone._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `stop-a` | Alert | "Stop every worker?" with Cancel and a red Stop all. | built |

### The inbox bar

_Over the cards._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `inbox-a` | Chips and four tools | Filter chips and "N hidden" on the left; find, unread only, filter, display on the right. | built |
| `inbox-b` | Filters as checklists | Fields (Type, From, Involved, Project, Priority) open into checklists; "Add filter…" finds any value. | built |
| `inbox-c` | Display options | Group by, Ordering, Show unread first, Show what's put off, in one popover. | built |
| `inbox-d` | Find in inbox | ⌘F opens a find line over the bar; Esc closes it. | built |

### Priority marks

_Each card's title._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `priority-a` | Bars and a red square | Linear's marks: red square for urgent, rising bars for high, medium, low; other icons pickable in Settings. | built |

### What's put off

_Under the cards, if shown._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `putoff-a` | Later list | Put-off cards with when they come back; Bring back or call it off. | built |

### A card, open

_The selected card._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `open-a` | Opens in place | Where it came up, the message, your reply, things to read, checks and facts, and the steps as options. | built |
| `open-b` | iPhone: detail screen | Pushed screen with Later, Reply, Done in the bottom toolbar. | built |

### A card's menu

_Right-click · iPhone long-press._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `cardmenu-a` | Context menu | Done, Ask or reply, Later times, Not needed, Move to, Rename, Open in Slack. | built |

### Text, links and mentions

_Card bodies, answers, the reader._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `md-a` | Markdown with pills | Markdown; work links as mention pills, web links with site and title, task names as chips, long text folds at 8 lines. | built |

### Feedback on a card

_Developer mode._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `feedback-a` | Box under a dashed line | Earlier feedback, then a field with Keep and Cancel. | built |

### Ids for developers

_Developer mode._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `devid-a` | Dim mono tag | c95, d12, t58, s3 on the head line. | built |

### Weighing an option

_The scale beside an option._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `weigh-a` | Reader page | What it does, why it's suggested, pros, cons, can it be undone, and its button. | built |

### People on a card

_The pills line._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `person-a` | Pill and hover card | Avatar and name; hover shows title, Slack, GitHub, what they're after, "More about…". | built |

### A person's page

_In the reader · iPhone form._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `personpage-a` | Known fields | What Pico knows, field by field, and what it doesn't yet; Edit. | built |

### A project's colour and icon

_Settings › Projects._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `look-a` | Swatches and icons | Ten colours, an icon grid, "Back to its own". | built |

### Phone numbers

_In any text._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `tel-a` | Link and copy | A tel link with a copy button; iPhone asks Call or Copy. | built |

### The Tasks view

_Tab to Tasks._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `taskrow-a` | Rows with ⎿ lines | Working, blocked, done; each task a line with repo, branch, time, then its latest line, proof or blocker. | built |

### Chat

_Tab to Chat._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `chat-a` | Bands and dots | Your line in a band, Pico's answer after a dot, the work it touches. | built |

### Settings, group by group

_Inside each Settings tab._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `rows-a` | Groups and rows | Groups of rows with switches, segments, tiles, swatches. | built |
| `rows-b` | iPhone: one list | A sheet: the Mac on top, a row per page, Developer Mode, Unlink. | built |

### Usage, in full

_Settings › Usage._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `spend-a` | Meters and where it went | 5-hour and weekly meters with resets; spend; where it went by project, PR, task or card. | built |

### Linking the iPhone

_Settings › Phone · iPhone first screen._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `pairing-a` | Mac: a code to scan | Tailscale status, a QR code, linked phones with Send a test and Unlink. | built |
| `pairing-b` | iPhone: Link your Mac | Three steps and Scan Code. | built |

### When Pico isn't running

_The panel._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `connect-a` | Start the daemon | "Pico isn't connected" and `pico serve`. | built |
| `connect-b` | Banner over the prompt | "X can't be reached: why" with Settings, only when something's wrong. | built |

### Switching views

_Panel footer · Tab._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `views-a` | Footer words | inbox 2/5, tasks, history, chat; usage, theme, gear on the right. | built |

### The island, open

_Point at the notch._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `islandopen-a` | Bar beside the notch | View icons and "N running" left of the notch; usage, gear, "N/M" right. | built |

### Tabs and the gear

_iPhone nav bar._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `tabs-a` | Strip and ringed gear | Inbox, Tasks, History, Chat along the nav bar; usage ring round the gear. | built |

### The composer

_Bottom of every iPhone tab._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `composer-a` | Glass field | +, the text, the shield, a send arrow when there's something to send. | built |
| `composer-b` | Strips over it | Reply pill, links, attachments and suggestions as glass capsules over the field. | built |

### Swipes and long-press

_iPhone inbox rows._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `swipe-a` | Mail's swipes | Right for Later (amber), full left for Done (green); long-press for the menu. | built |

### Pico Camera

_iPhone._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `camera-a` | Modes and a shutter | Full-screen dark camera; modes along the bottom, each sending with its own words. | built |

### Scanning the Mac's code

_iPhone, Link your Mac._

| Id | Idea | What it is | Status |
|---|---|---|---|
| `scanner-a` | Camera with a hint | Full-bleed camera, the code highlighted, "Point at the code on your Mac". | built |

## Notes

- 2026-12-08: catalog started, 68 ideas across 17 parts of the app. Nothing picked yet.
- 2026-12-09: `list-e` (Linear's inbox: priority marks, unread only, filters, display options) and
  `card-e` (the unread dot) built, as asked with Linear's screenshots. `list-c` dropped: the
  priority mark says how urgent each card is, without colour on the card. Not drawn in the
  catalog: the app is the drawing.
- 2026-12-09: Undo split into "Card decisions" (`undo-d` built, replacing `undo-a`) and "Sending from
  the prompt" (`undo-f` built; `undo-g`, `undo-h` added to compare). Every part of the app now has a
  section with today's version (33 new ids); every idea has a Window button for the whole Mac panel
  and the iPhone with it in place. The menu is grouped: Prompt, Inbox, Cards, Decisions, People &
  projects, Tasks & history, Settings & usage, Island, iPhone.
- 2026-12-09: The drawings play. Hovering or clicking shows what really happens, then it resets:
  Send or a choice folds a card into its Undo line (5 s, a fuse; Undo or ⌘Z brings it back, left
  alone the next card moves up), the prompt's "↩ Sent" chip counts down and gives the text back,
  menus open, switches and tabs switch, cards open, typing and steps play out; in the Window
  previews too. The island is drawn live in place (the Mac's menu bar and notch, the iPhone's lock
  screen with the Dynamic Island), stepping through connected, working, needs you, done and
  disconnected. Added `island-d` (Pico beside the notch, built) and the iPhone's Live Activity
  (`live-a` built, `live-b` idea: "Mac disconnected").
