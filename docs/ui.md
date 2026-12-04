# UI rules

The panel's look, so every new piece matches. Tokens live in `ui/src/app.css`.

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

## Interaction
- The normal arrow cursor everywhere; the hand only on links.
- No movement that carries things across the panel (requests used to fly to their tab): things
  appear and go in place.
- A card you haven't opened has one mark, `NewMark` (a bell with a dot; `NEW_MARK` switches it
  back to the pill).
- Every button has a hover state (`--hover` background or a darker border).
- What you can type into keeps focus: clicks elsewhere in the panel send typing back to the
  prompt, except in Settings, menus and editors.
- Nothing important is behind a hover or a click when it's what you came for: info you asked
  for is shown in place.

## Words
- No internals (workers, agents, sessions, tasks) in what you read: "Resolve the incidents".
- "Done" when something's finished, not "Dismiss". "Later, or not needed…" holds the rest:
  remind me later, or put away as not needed (and say why, so monism learns).
- Tabs mean one thing each: **cards** what needs you or is worth knowing now; **tasks** the
  work, running and finished; **history** what you handled and how; **chat** what you said to
  monism and its answers.
- Gender-neutral; never guess from a name.
- Files in the reader: `.md` as Markdown; `.txt` the same but with its line breaks kept, and
  tables a database printed (`a | b` over `---+---`, or boxed in `+---+`) drawn as tables, numbers
  right-aligned; anything else as written, in monospace.
- The island (Settings → Appearance → Island): pure black, colour only as neon points of light
  (teal running, amber cards, pink decisions, red urgent); it grows out of the notch with a
  spring, and the panel inside fades in once there's room. Never shows anything but monism's own
  work.
