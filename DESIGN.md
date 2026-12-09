# Pico's design system

How Pico looks and behaves, on the Mac and the iPhone, so every part fits with the rest. Read this
before adding or changing anything you can see. The details (sizes, edge cases, how each piece
behaves) are in [docs/ui.md](docs/ui.md); the tokens are in `ui/src/app.css` and, for the iPhone,
`phone/Pico/Views/Components/Theme.swift`; ideas being weighed are in
[docs/ui-ideas/](docs/ui-ideas/README.md). What Pico does, as a product, is in
[docs/design.md](docs/design.md).

## What it should feel like

A quiet instrument you glance at. Mostly black (or white), mostly still, with a few points of
colour that each mean one thing. You see what needs you and nothing else; anything more is one
step away, and comes back the way it came.

## Principles

1. **Only what you need now.** Every screen answers one question: what needs me? Everything shown
   has to earn its place by helping you decide or act. What you already know (your own setup, what
   you asked, how Pico found it) isn't repeated.
2. **More is always one step away.** Nothing is hidden for good, and nothing is buried two levels
   deep. Each level of depth (below) adds one kind of detail, and you can always go back.
3. **Show, don't tell.** A chip with a live status beats a sentence about it; a button beats "you
   could…". Words are short and plain.
4. **One way to do each thing.** One pill per kind, one button look, one menu look, one reader. A
   new need reuses a piece before it gets a new one.
5. **Colour means something.** Surfaces are black, white and greys. Colour is only for meaning
   (status, kind, a problem), on icons, dots and chips, never on backgrounds or text.
6. **Still, not busy.** Things appear and leave in place. Nothing flies across the panel, pulses
   for attention or moves what you're about to click.
7. **Decisions come complete.** A decision says why it's needed and lays out each option, so you
   never have to go looking. The question is the concern itself, not a list of the options below it.
8. **Same on both.** The Mac and the iPhone share words, colours, marks and order. What the Mac does
   with a pointer or keys, the phone does with touch; the phone may feel native, not look stock.

## Levels of depth

Pico shows things in layers. Each layer has a budget: what it may show, and no more. When
something doesn't fit a layer's budget, it moves down a layer; it doesn't squeeze in.

| Layer | Where | It may show | You go deeper by |
|---|---|---|---|
| **Glance** | The island, the menu bar Pico, the iPhone's Dynamic Island | That something needs you, and how urgently: points of light, a count, Pico's pose | Opening the panel |
| **List** | The inbox's cards, tasks, history | Per item: its priority's mark, a title, its age, chips for where it belongs, one line of what Pico found | Clicking the card |
| **Card** | An open card | What you need to decide or act: the question, the options (one line each), the next steps, the facts that bear on them | Clicking a chip, a step, ⚖ on an option, Read |
| **Reader** | One panel over everything | The whole of one thing: a proposal, the checks, a file, an option's pros and cons and whether it can be undone | Asking about it |
| **Ask** | The card's short chat ("Ask about this…") | Answers to your questions, with more context than the card holds; you can decide right there | — |

Rules that keep the layers honest:

- **A layer never repeats the one above it.** The open card doesn't restate its title; the reader
  doesn't restate the card.
- **Going deeper never moves what you were looking at.** A card opens where it is; the prompt never
  moves; the reader goes over everything and closes back to the same place.
- **Nothing nests.** No card inside a card, no indent inside a card. More of something opens the
  reader.
- **What you came for isn't behind a click.** If you asked for it, it's shown in place. Only extra
  detail is a step away.
- **A closed card is enough to triage.** From the list alone you can tell what each card is, where
  it belongs and whether it's yours to handle now.

## The pieces

Everything on screen is built from a few pieces. New UI is a new arrangement of them, not a new
piece, unless none fits (then it's added here and in [docs/ui.md](docs/ui.md)).

### Surfaces
- **Panel**: the page, solid `--panel`. No glass, no translucency, no border of its own (macOS
  draws the window's edge).
- **Card**: a rounded box on the panel, an edge so faint it only separates (`--border`). An open
  card's edge is a stronger grey (`--border-strong`), never coloured. No coloured edge bars, glows
  or tinted backgrounds.
- **Group** (Settings): rows in one rounded box, a hair lighter than the panel (`--group`).
- **Reader and dialogs**: one panel centred over everything, the rest dimmed (`--overlay`).

### Text
- Sans everywhere; monospace only for code, commands and terminal output.
- Three inks: `--text` for what you read, `--muted` for what supports it, `--dim` for what's barely
  needed (ages, hints).
- Card titles 13–14px; secondary text and pills 11–12px; nothing under 11px.
- Group headings are small and quiet; they label, they don't shout.

### Marks
- Lucide icons, one stroke weight. An icon's colour carries the meaning (an open PR green, a
  merged one purple); the icon's shape says the kind.
- Pico, the ring, is the only mascot: in the menu bar, the island and when nothing needs you.
- One "new" mark (`NewMark`): a dot in the accent at the left edge of a card you haven't opened,
  like Mail's. One priority mark (`PriorityIcon`) before each card's title: bars like a signal,
  red for urgent; how many levels and each one's icon are in Settings → Appearance. No other
  badges.

### Pills
Everything small and round is a pill: full radius, one 1px border, one height per kind, no fill.
- **Chips** (`--chip-h`, 20px, 11px text): where something belongs (project, PR, issue, task),
  under a card's title.
- **Card buttons** (`--pill-h`, 24px, 12px text): Read, Checks, Details, files.
- **People** (`--chip-h`): a photo or initials, then the name, among the chips; hovering shows who
  they are, a click opens all Pico knows about them (the reader).
- **Mentions** in text: text height, a `--hover` tint, no border.
- What matters first stands out by its icon's colour, never by a fill or a bigger size.

### Controls
- **Buttons**: one look (`.btn`). `primary` is the only filled control (Send, Connect, the one
  main step); `quiet` has no border; `danger` is red text. Sentence case.
- **Settings controls**: Segmented (two to four short choices), Switch (on or off), Select (a long
  list), Tiles (choices you can see), Field (text).
- **Menus**: one look (`.menu`), opened at the button or the pointer. Where several can be picked
  (the inbox's filters), each choice has a checkbox, ticked in the accent; a menu of one choice
  has no boxes.
- **Focus rings**: only once you use the keyboard in a control; never from a click, a menu or
  popover opening or closing.
- **The prompt**: always on screen. One field; **+** and the shield sit in it, then Send. Chips sit
  in the text like words.

## Colour

Colour is a vocabulary. Each colour means one thing everywhere, on both devices, in both themes.

| Colour | Token | Means |
|---|---|---|
| Accent (teal unless you pick another) | `--accent` | You: the caret, your picks, selections, the main step's fill, what you haven't opened yet |
| Green | `--green` | Done or good: a check passed, an open PR, a step done |
| Purple | `--merged` | Merged or completed (GitHub's purple) |
| Red | `--red` | A problem: a failed check, urgent, out of usage |
| Yellow | `--yellow` | Careful: full access, usage running low |
| Blue | `--blue` | A link or mention you can follow |
| Neon teal, amber, pink, red | `--neon*` | The island's points of light: running, a card waiting, a decision, urgent |
| Project colours | per project | Which project: its chip, its group, its icon in the filter menu. Picked in Settings → Projects from ten (gray to pink), else its own |

A new meaning gets a new row here before it gets a colour in the app. If two meanings would share
a colour on one screen, one of them is wrong.

## Space and shape

- Corners: `--radius` (12px, macOS's) for panels and cards, full round for pills, 10px for menus,
  8px for icon buttons, 6px for a menu's rows.
- Icon buttons have room around the icon (7px) so the hover isn't tight.
- One gap between sibling items in a list; a larger one between groups. Alignment follows the text,
  not the icons.
- No scrollbars; lists still scroll.

## Motion

- Things appear and go in place, quickly. No travel across the panel, no bounce, no pulsing for
  attention.
- The island grows out of the notch with a spring; that's the one large movement, and it's Pico's
  own.
- Live state (running work) moves only inside its own mark, never the layout.
- Taking something back is shown on the thing itself (hazed, with the time left), not in a toast
  somewhere else.

## Words

- Plain and short. No internals: not workers, sessions or agents, but what's being done ("Resolve
  the incidents").
- "Done" when it's finished; "Later, or not needed…" for the rest.
- Titles say the concern, not the source ("Deploy blocked by a failing check", not "New Slack
  message").
- Shortcuts appear only in a tooltip, never as keycaps on screen.
- Gender-neutral; never guess from a name.

## Interaction

- The arrow cursor everywhere, the text cursor only where you type, the hand only on links.
- Every button has a hover (`--hover`); keys and the pointer pick the same row.
- What you type into keeps focus; clicks elsewhere send typing back to the prompt.
- Acting on a card retires it, and you can take it back for a few seconds.

## The Mac and the iPhone

- Same tokens (`app.css` ⇄ `Theme.swift`), same words, same order of things, same levels of depth.
- The Mac's right click is a touch and hold on the phone; the reader is a pushed screen or a sheet;
  hover tooltips become touch and hold.
- The phone's prompt stays on screen like the Mac's. Native gestures, menus, sheets and glass
  toolbars are welcome; stock-iOS looks (inset grouped lists for content, big tinted buttons) are
  not.
- Where room is short the phone draws the same thing smaller (usage is a ring round the gear, not a
  number), never a different thing.

## Details

Pico is made by its details: a key that's already where your hand is, the next card ready after a
decision, a chip that saves reading a sentence. Details aren't polish added at the end; each one is
designed, and each one has a reason.

- **Every detail serves a story.** The stories, with how fast each should be, are in
  [docs/stories.md](docs/stories.md). A detail names the story it speeds up; one that can't is
  removed. A new story comes before the details it needs.
- **Speed is the measure.** Faster to see, to understand, to decide, to act. Count it: seconds,
  clicks, words read, places looked. A detail that makes any of them smaller is worth building; one
  that adds to any needs a reason.
- **Understanding first, then deciding.** Most time is lost reading, not clicking. Prefer a detail
  that removes a sentence (a chip, an icon's colour, the concern as the title) to one that saves a
  click.
- **The fastest path is the default.** The suggested option is first and on Return; the prompt has
  focus; the next card is ready. Other paths are there, never in the way.
- **The hundredth time matters most.** Design for someone who uses Pico all day: keys for what's
  done often, nothing to dismiss twice, nothing that re-explains itself. The first time is helped
  by clear words, not by tours.

Every element is designed in all its states, not only the one in the mock:

| State | Ask |
|---|---|
| **Empty** | What does none look like, and does it say why? |
| **One, a few, many** | Does it hold with one item, and with fifty? What folds away? |
| **Long** | A long title, name or path: where does it cut, and how do you see the rest? |
| **Loading** | What shows before the data, without moving when it arrives? |
| **Failed** | What went wrong, in words, and what you can do about it? |
| **Live** | When it changes while you look, does anything move under your pointer? |
| **Done** | After you act: what's taken back, where does focus go, what's next? |
| **Keys** | Can you do it without the pointer? Is the key the one you'd guess? |
| **Touch** | The same on the iPhone: what's the hold, the swipe, the sheet? |
| **Both themes, every accent** | Does it read on white and on black, in each accent? |

## Adding something

Before it ships, a new or changed element passes these:

1. **Which story does it serve?** Named, from [docs/stories.md](docs/stories.md), and it makes
   that story faster.
2. **Which layer is it?** It shows only what that layer may show, and goes deeper the same way as
   its neighbours.
3. **Which piece is it?** A chip, card button, button, control, menu, mark or surface from above.
   If none fits, add the piece here first.
4. **Does its colour mean what the table says?** If it's colour for decoration, drop it.
5. **Is anything said twice?** On the same screen, or by the layer above.
6. **Does it move anything you didn't touch?**
7. **Are all its states designed?** The table under Details.
8. **Is it on both?** The same on the iPhone, with a test and a snapshot, and its row in
   [docs/features.md](docs/features.md).
9. **Was it weighed?** Ideas for how a part could look go in [docs/ui-ideas/](docs/ui-ideas/README.md)
   first; the picked one is marked `built` when it ships.
