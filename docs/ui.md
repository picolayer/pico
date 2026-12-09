# UI rules

The details of the panel's look, so every new piece matches. The system they belong to, its
principles and levels of depth, is [DESIGN.md](../DESIGN.md): read it first. Tokens live in
`ui/src/app.css`.

## Colour
- White, black and greys do the work. Colour is for meaning only: icons, chips, a status dot,
  red for a problem. No tinted backgrounds on cards or buttons.
- Light and dark themes come from the same tokens (`--text`, `--muted`, `--dim`, `--border`,
  `--border-strong`, `--hover`, `--raised`, `--panel`).

## Type
- Sans everywhere (`--sans`); monospace only for code and terminal output. `Code` in any text
  (cards, steps, replies) is monospace on a light background, like Slack and Notion.
- Card titles 13–14px; pills and secondary text 11–12px; never smaller than 11px.

## Pills
Everything round and small is a pill: full radius (999px), one 1px border, one height per kind.
- **Chips** on the line under a card's title (project, PR, issue): `--chip-h` (20px), 11px
  text. The title keeps the whole first line. The project chip says its space first: `Amplified ›
  monorepo`.
- **Where it came from** (Slack) is a small one-colour mark, not a chip: a source isn't a project.
- **Tasks** named in text are pills with their status icon; they open a pop-up with what the task
  did, how it ended and its thread. Never a bare `t24`.
- **Buttons on a card** (Read, Checks, Details) and files in the prompt: `--pill-h` (24px),
  12px text, no fill. What matters first stands out by its icon's colour, never by a fill or a
  bigger size.
- **Mentions** inside text (`#21989`): text height, tinted background (`--hover`), no border.
- Primary actions (Send, Connect) are the only filled controls: `--text` background.

## Settings
Settings is built from a few shared pieces (`ui/src/lib/components/ui/`), like macOS's own:
- **Group**: a heading, its rows in one rounded box (`--group`, a hair lighter than the panel),
  a hint under it. **Row**: what it is on the left (with a line about it), its control on the
  right; `stacked` puts the control under it (tiles, text boxes, lists). Rows part with hairlines.
- **Controls**: `Segmented` for two to four short choices, `Switch` for on or off, `Select` (the
  system's own pop-up) for a longer list, `Tiles` for choices you can see (theme, look), `Field`
  for text, `Button` for actions. Picks are the accent: a tile's ring, a switch that's on.
- One button look everywhere, `.btn` in `app.css` (the `Button` component, or the class on a
  bits-ui button such as a dialog's actions): `--pill-h` tall, full round, one border; `primary`
  the only filled one, `quiet` borderless, `danger` red text. Words in sentence case ("Stop all").

## Menus
- One menu look (`.menu`, `.menu-item` in `app.css`): on the page itself, at its button or the
  pointer; rows of an icon and words, a hint on the right, the row under the pointer or keys on
  `--hover`. bits-ui's `DropdownMenu` for a button's menu (keys, focus); closing one gives typing
  back to the prompt.
- The prompt keeps two buttons before Send: **+** (add files, a screenshot, a recording,
  dictate) and the **shield** (what work may do without asking: ask, accept edits, approve for
  me, full access; full access in yellow, the one that never asks).
- How much usage is left sits by the gear: the account Pico works on now, by its tighter window;
  yellow under a quarter, red under a tenth or when every account is out. The tooltip has every
  account; a click opens Settings on Usage.

## Interaction
- The normal arrow cursor everywhere, over text you read and the gaps between controls too; the
  text cursor only where you type; the hand only on links.
- A menu opens at the pointer: it's put on the page itself, not inside the island's moving frame
  (a transformed parent shifts `position: fixed`).
- No movement that carries things across the panel (requests used to fly to their tab): things
  appear and go in place.
- A card you haven't opened has one mark, `NewMark`: a 7px accent dot in the card's left margin,
  so the title doesn't move when it goes.
- Each card's title starts with its priority's mark (`PriorityIcon`): three bars, more filled for
  more urgent, a red square with ! for urgent. Two, three or four levels (Settings → Appearance →
  Priorities; with fewer, P1–P2 or P1–P3 show together), each with its icon. Grouped by priority,
  the group's head has the mark and the cards don't.
- The cards view is the **Inbox**. Over it, right-aligned: unread only (the tray with an accent
  dot), the filter menu (type, from, project, priority; "Add filter…" finds any value; several at
  once, within a field any of them) and display options (group by none, priority, project or
  type; order by priority, newest or oldest; unread first; what's put off). Each filtered field is
  a chip on the left with ×; "N hidden" says what's filtered out, and an empty result says so with
  Show everything. The open card stays while it's open, though opening it made it read. Kept per
  device. ⌘G steps through the groupings.
- ⌘F (or the magnifier in the inbox's bar) opens "Find in inbox…" over the cards: only cards
  with every word typed show (title, text, project, who it's from, where, PR and issue numbers).
  ↓ or ↵ opens the first, Esc closes it and puts everything back; an empty result says what was
  looked for.
- Menus and popovers that open out of the panel close when the island goes back into the notch
  or Pico loses focus (`menus.ts`), and hand the keys back to the prompt when they close. No
  focus ring on icon buttons or the buttons that open menus: their hover is their only highlight.
- An attached file in the prompt can be looked at before it goes: click it to select it (an
  accent edge), then Space, as in Finder; or double-click it, or Preview in its right-click menu.
  The reader shows an image, text (its first 512 kB), a PDF, a video or a recording; Space or Esc
  closes it. Selected, Delete takes it off and ← → move along. On the iPhone, a tap opens it in
  Quick Look; touch and hold for Preview or Take Off.
- The views at the bottom have icons (inbox, tasks, history, chat); in the island's bar, beside
  the notch, the icons alone.
- Every button has a hover state (`--hover` background or a darker border).
- Icon buttons have room around the icon (7px, 8px corners), so the hover background isn't
  tight on it; hovers use `--hover`, not `--raised` (which is all but black on black).
- Opening a card keeps it where it is; only a card out of sight (reached with ↑↓) scrolls in.
- A click on a closed card always opens it (its text can't be selected by accident); an open
  card's text can be copied, and the click that ends that selection leaves it open.
- No coloured outlines: the open card gets a stronger grey edge. The prompt's edge stays the same
  focused or not (focus goes back to it after every click, and a changing edge blinked).
- Edges in dark mode are barely there (`--border` #141519, `--border-strong` #1f2126): lines to
  separate things, not to look at.
- The desktop panel has no border of its own: its edge is macOS's (the window's rim and shadow).
- The app icon (Settings → Appearance) is one of fourteen styles, each in the accent or a colour of
  its own (gradients for the white 3D ring and the soft 3D one). Pico's own is the ring in soft 3D
  on black (teal: the main logo); a developer build's is the white ring on a blueprint.
  `ui/src/lib/icons/art.ts` draws them all as SVG: the Mac's Dock icon from it while Pico runs, and
  `ui/scripts/app-icons.ts` the Mac's own icon, the iPhone's icon sets and the menu bar's Pico.
  The design and every option tried: PR #27 (`design/icon-explorations`).
- Pico, the mascot, is the ring with a face, in pixels: in the Mac's menu bar (a template image, its
  pose as the brief goes: `icons/tray.ts`), in the iPhone's Dynamic Island (a Live Activity:
  `phone/Pico/Model/Island.swift`, drawn by `PicoActivity`), and when nothing needs you. The iPhone
  draws it natively (`phone/Pico/Shared/PicoMascot.swift`), in the accent.
- The accent (Settings → Appearance) is one of six, with a shade for each theme (`light-dark()`);
  it colours the caret, picks and selections, and the app icon unless that has a colour of its
  own. Status points keep their own colours.
- A card's message starts with where it came from: the source's logo, then who sent it.
- The prompt has no mark before it: the placeholder and its frame say what it is.
- Chips in the prompt are inline, like text (not boxes): beside a box WebKit drew the caret at the
  box's height, and at a line's end it jumped to the far right. A chip at the start or the end of a
  line has an invisible character beside it, so the caret has text to sit in (not inside the chip,
  not off at the far end); Backspace steps over it and takes the chip whole. It's never sent.
- A dialog opens on its content (the keys scroll it), never with Close picked.
- A list that appears under a still pointer keeps its first item picked: pointing picks only when
  the pointer moves.
- What you can type into keeps focus: clicks elsewhere in the panel send typing back to the
  prompt, except in Settings, menus and editors.
- Nothing important is behind a hover or a click when it's what you came for: info you asked
  for is shown in place.

## Words
- No internals (workers, agents, sessions, tasks) in what you read: "Resolve the incidents".
- "Done" when something's finished, not "Dismiss". "Later, or not needed…" holds the rest:
  remind me later, or put away as not needed (and say why, so Pico learns).
- Tabs mean one thing each: **cards** what needs you or is worth knowing now; **tasks** the
  work, running and finished; **history** what you handled and how; **chat** what you said to
  Pico and its answers.
- Gender-neutral; never guess from a name.
- Files in the reader: `.md` as Markdown; `.txt` the same but with its line breaks kept, and
  tables a database printed (`a | b` over `---+---`, or boxed in `+---+`) drawn as tables, numbers
  right-aligned; anything else as written, in monospace.
- The island (Settings → Appearance → Island): pure black, colour only as neon points of light
  (teal running, amber cards, pink decisions, red urgent); it grows out of the notch with a
  spring, and the panel inside fades in once there's room. Never shows anything but Pico's own
  work.
- The island follows the theme, but stays black: in the light theme its top bar (counts, views,
  Settings) is still on black (`.on-black` keeps the dark tokens), and what's inside sits on
  white in a thick black frame (`--frame`, 8px): the prompt, with what you asked under it, on one
  white tile; the cards (or tasks, history, chat, Settings) on another; black between them.

## The iPhone
- The same words, colours and marks as the Mac (`phone/Pico/Views/Components/Theme.swift`
  mirrors these tokens); what the Mac does with a pointer or keys, the phone does with a touch:
  the right-click menu is touch and hold (or ⋯ on a card's screen), the reader is a pushed screen
  or a sheet, the inbox's filter and display options are the phone's own menus.
- The prompt: **+** (Photos, Take Photo, Files, and Paste when you've copied a picture) on the
  left, the shield on the right, then Send; above it, what you asked, the card it replies to
  ("↳ title", ✕), the links you've typed as chips (the Mac's chips sit in the text; a phone's text
  field can't hold them), the files going with it, and suggestions for the word being typed (in
  the layout, never over what's attached).
- How much usage is left is a ring around the gear, not a number beside it (the tabs need the
  room): quiet while there's plenty, yellow under a quarter, red under a tenth or when every
  account is out; touch and hold the gear for Usage, where the numbers are.
- Links in text are underlined (the ink is the same as the words'); a task id Pico knows (`t24`)
  shows the task in a sheet over what you're reading, as the Mac's popover does, with its thread.
- Next steps that can go together have a box to tick (squares, not circles: a step's own mark is
  a circle), then Do These 2 under them, as on the Mac.
- A Slack sender's name is in the ink and semibold: it opens a DM with them. Slack links open
  in the Slack app.
- Every feature's status on both is in [features.md](features.md).
- Ideas for how each part could look, picked or not, are in [ui-ideas/](ui-ideas/README.md).
