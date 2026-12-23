# Requests

Everything asked for, in order, ticked when it's done. The design they come from is in
[model.md](model.md); the previous app's list is in `~/Developer/pico/docs/requests.md`.

- [ ] Rebuild Pico from scratch, one feature at a time: each built, tried by you and changed until
  you're satisfied before the next. GPUI for the desktop app; a new backend; every feature with
  benchmarks, end-to-end and behaviour tests; the previous app as the reference for its good parts.
- [x] Feature 1, the spotlight panel: the hotkey opens a floating panel with the prompt; what you
  type is an event in the new hub's log and shows as your request; it survives a restart; the
  design tokens, theme and keyboard everything else builds on. *Reviewed and done (2026-12-10).*
- [x] The Rust follows best practice, with no Java-isms or vibe-coded slop: reviewed against published
  lists, fixed (clones in rendering, blocking calls in async handlers, impossible-branch panics,
  boxed callbacks, stringly-typed data, a single-use trait method set, dead test code), written down
  in docs/rust.md and enforced by workspace lints.
- [x] Feature 1 feedback: no fade when the panel closes; the hotkey set in a config file; the
  config a TOML file; no "sending" flashing after Enter; a Dock icon and a menu bar icon by
  default, each one off in the config.
- [ ] A GitHub repo for pico-next: not yet (2026-12-10).
- [x] Font family and size set in the config file.
- [x] Themes, chosen in the config file, so people can use different ones.
- [x] Corner radius from square to a full pill, in the config, for every element or per element.
- [x] A Settings window that changes the config: categories on the left, settings on the right.
- [x] The menu bar icon's menu shows the hotkey beside Open, and has Check for Updates… and
  Settings… (⌘,).
- [x] The app menu has About Pico, Check for Updates… and Settings….
- [x] Corners feedback: swatch ends poke out of their rounded strip; −/+ jump as the value changes
  (reset belongs on the left); "full" turns big boxes and the panel into ovals; a dark outline
  around the panel in light mode; the panel's corners don't go square; the switch knob doesn't
  follow the radius. (Settings' own window corners are macOS's to draw.)
- [x] The blinking caret is too small and doesn't scale with the text size. (Too thin: only by
  forking gpui-base, which we won't; the caret stays 1 point wide.)
- [x] Move away from GPUI (fighting the renderer isn't worth it; no forks). Stacks of other ADEs
  looked at: T3 Code and Orca are Electron + React, Linear is React (Electron on desktop).
- [x] The same app in React, and a performance comparison with the GPUI one (docs/compare.md).
- [x] Delete the GPUI version; keep the React one.
- [x] Components: shadcn on Base UI (`base-mira`, as T3 Code), themed by Pico's settings.
- [x] A white flash when Settings opens and closes.
- [x] Clicking Settings should make the top-left menu Pico's (also with the Dock icon off). The
  panel stays as Spotlight is, leaving the menu bar alone; the menu bar is for Settings and,
  later, the window.
- [x] The hand cursor only over links, as in Mac apps; the arrow over everything else.
- [x] Switching theme or mode in Settings makes the window glitch or blink.
- [x] The switch's knob presses against its track's edges.
- [x] Font as a scrolling picker of installed fonts, the size as a picker to its right.
- [x] Corners: keep the defaults, no settings, until more customisation is needed.
- [x] Mode above Theme; no explanation under any setting; search at the top of Settings' sidebar.
- [x] More space between a dropdown's highlighted item and the popup's edges.
- [x] Themes ink and paper, from the sanrok.com screenshot.
- [x] The official Nord theme.
- [x] Clicking a switch makes the Settings window glitch (it lost focus for a frame).
- [x] The theme picker as a dropdown, each row a capitalised name and its palette.
- [x] The theme picker not so wide, the palette close to the name.
- [x] Switches centred in their rows, text in line with controls.
- [x] Dropdowns open below their button; the font list shorter, with search; the size picker narrower.
- [x] No scrollbar in the font list.
- [x] A formatter for the app's code; drop the unused `cn` package. (Keep the name "Pico React" for now;
  file size is fine while the code is clean.)
- [x] Two more views beside the spotlight panel, and a setting to choose between them (Settings →
  Appearance → View, at first in General): the window (a sidebar like Linear's, the inbox beside it) and the island (out
  of the notch, at the top of the screen).
- [x] ⌘W closes Settings.
- [x] The typing caret 1 point wider (2 points).
- [x] Settings' pages no wider than reads well in a wide window.
- [x] The error dialog "Cannot read properties of undefined (reading 'config')" kept showing up
  (from the test runs: the system's appearance changed before the settings were read).
- [x] The island, as before: no bounce when it opens, no shadow.
- [x] The log refuses changes: the database itself won't change or delete an event, whatever
  writes to it.
- [x] The island's animation was very buggy: its window now stays on screen (see-through, the
  pointer going through but over the island) instead of hiding and showing, as the previous
  Pico's did, with its timings (out in 0.26 s, back in 0.2 s).
- [x] The window: Settings is just an icon; the sidebar can be hidden (its button, ⌃⌘S) and stays
  as you left it; no "Inbox" title at the top.
- [x] The window and Settings framed as in Rex: the sidebar on the window's ground, what's open in
  a rounded panel inset from the window's edges.
- [x] In the window view ⌥Space puts away the main window only, not Settings.
- [x] The island still lagged now and then and jiggled like jelly when closing: profiled on screen
  (Chromium's trace of every frame, and a 120 fps recording of the notch), with rows in it, and
  checked against the previous app. Fixed: the corners where it meets the top edge were square at
  first, then blinked smooth; the keyboard was given back by taking its window away and back,
  which showed an old frame and a shadow; the caret's endless CSS blink had the page draw every
  frame; opening waited two frames; the page drew each frame of the motion, which Chromium
  sometimes ran a frame late. Now the compositor moves its outline (curves included), nothing
  is dropped or late, and `bun run profile` checks it.
- [x] The sidebar's button by the window's buttons didn't take clicks.
- [x] The island stays at the notch when you switch desktops left and right, as in the previous
  app: its window is in a space of its own above every desktop, and stationary (Mission Control
  leaves it too). *Tried by you: works (2026-12-10).*
- [x] A setting to open the island on hover (Settings → Appearance → Island opens: On Hover, the
  default, or On Click): resting on the notch for 70 ms opens it, leaving it for 90 ms closes it
  unless you're typing in it, as the previous app's did.
- [x] A tap on the trackpad when a click on the notch opens the island. Taken out again: it
  didn't feel good, and it isn't worth refining.
- [x] With the Dock icon off, Pico is never in the Dock: Settings and the window open without
  Pico's menu bar (macOS gives an app out of the Dock none). Its shortcuts still work. (It was in
  the Dock while Settings was open, to have the menu bar, as asked on 2026-12-10; this replaces it.)
- [x] No scrollbar in the island (it got shorter as the island opened).
- [x] The island doesn't open while Mission Control is up: the pointer at the notch doesn't count
  until it has left, the hotkey does nothing, and an open island closes. *Tried by you: works.*
- [x] A setting for screens without a notch (Settings → Appearance → Without a notch): a notch, a
  pill (the default), or nothing until the pointer touches the top of the screen there. *Tried by
  you: works.*
- [x] A Settings gear in the panel and the island, for when there's no Dock or menu bar icon.
- [x] The island follows the theme, light or dark: a panel in the theme's colours inside the
  island's black, which stays as its frame.
- [x] The island's settings in an Island section of Appearance, shown only when the view is the
  island.
- [x] The window (and Settings) had a dark outline other apps' windows don't: macOS drew the edge
  for the system's mode (dark) round Pico's light window. macOS now draws Pico's windows, menus
  included, in Pico's mode.
- [x] A click on the notch again puts the open island back, as Esc does.
- [x] Bug: the island opened by a click, closed by a click outside, then opened by a click again,
  stayed open on the next click outside. A click anywhere but on the island now closes it whether or
  not macOS says the island lost the keyboard (also on the menu bar or the Dock).
- [ ] Feature 2, cards: the only things that ask for your attention, above what you said in every
  view. A note (something to know; Done) or a choice (options, one suggested, and why), with a
  priority (P0 urgent to P3), a title, a line, and text and facts. Most urgent first, choices
  before notes, then newest; new until opened on any device. Opened inline (→ or Return); Return
  takes the suggestion (a note's Done), ⌘1–⌘9 any option; an answer is held 5 s with Undo (⌘Z) and
  a fuse, then counts and the card goes. Kept in the hub's log as events; `POST /v1/cards` and
  `pico-hub card`/`pico-hub demo` put them up until the lead does.
  - [ ] Reviewed: too much at once, in different looks, too long, the same things over and over,
    and the buttons too small for a real decision. Open, a card now says first what it's about (its
    line, its text), then what you can do: each option a button as wide as the card, its words
    whole however many, the suggested one filled and saying why (no line after them repeating it);
    the rest under tabs, one open at a time, each saying how many it holds: Details (its facts,
    where its work is, extensions' fields), Messages, PRs and issues, People. Nothing on the row is
    shown again open. A note's Done is as wide as its words.
    - [ ] Reviewed: the body wasted the room left of the title, the tabs belong above the options,
      the suggested option was too colourful, and the tabs need icons (understood faster than
      words). The body is as wide as the card; the tabs come before the options, each an icon and
      its count (named under the pointer); the suggested option is edged and tinted in the accent,
      its words in the text's colour. *Built; waiting on your review.*
- [x] Bug: closing on a click outside lagged by half a second. Now at once: a click into another app
  is heard as Pico stops being the app in front (Electron dropped macOS's word that the island lost
  the keyboard), and any other click as the mouse button goes down, not from macOS's count of
  clicks, which comes about every half second.
- [x] The whole codebase checked: clean, best practice for its stack, no dead code, no comments that
  only restate the code, clear types. Rust and the desktop app reviewed apart and every change
  read before keeping it; two real bugs found (a client could miss a change written at the same
  moment as another; the Undo fuse jumped ahead when its row was drawn again) and fixed.
- [x] From the review, all four agreed: a card is new only while it's up (an answered card has been
  seen, so it can't be); the hub's health says only its version; the messages between the app's
  windows and its main process typed by one map, so a misspelled name doesn't compile; the caret
  drawn as its own component, its blinking drawing only itself.
- [x] The inbox's controls, as Linear's: ⌘F Find in inbox; Show unread only; filters from an "Add
  filter…" menu (⇧⌘F, each field a submenu of checkboxes, both filterable), shown as chips (a
  click changes one, × takes it off, + adds another); display options (⌘G): ordering (priority,
  newest, oldest), grouping (none, priority, type), show unread first; kept on this Mac, but what
  was found. Linear's priority marks on each card (bars for low, medium, high; a red square with
  "!" for urgent; dashes for none). Filters for who it's from and which project come once cards
  carry people and projects; Linear's priority inbox (Priority and Other tabs), snoozed cards and
  badge counts once there's Later and a badge. Reviewed: works well.
- [x] An unread card opened stays where it is (with Show unread first, or Show unread only) until
  it's closed or another opens, then goes where it belongs; ↓ goes on from where it was.
- [x] Bug: the display options stayed on screen after the island went back into the notch (and the
  island's window kept taking clicks there). What's open over the inbox closes as the island
  goes, or as Pico loses the keyboard.
- [x] A filter's values (Type, Priority) open to the right of the "Add filter…" menu, as menus do,
  not back over it on the left: the island's window has room past its sides for them now (the
  pointer still goes through there). The panel and the window end at their edges, so there they
  still open to the left. Found on the way and fixed: Esc in a popup also put the island (or the
  panel) away, and ↓ ↑ in a menu moved the pick in the inbox behind it.
- [x] Decisions (choice cards) are marked with a signpost, on each card and in the Type filter;
  notes with a scroll of text. Choices are called Decisions in the Type filter (its chip, and
  grouped by type).
- [ ] Settings → Inbox, a new category for everything about the inbox, and in it Cards: how a
  card looks, as a browser lets you arrange its toolbar. A card as the inbox draws it on top,
  changing as you do; every part of its row (unread dot, priority, type icon, title, summary,
  age), each with a switch (the title always shows), dragged by its handle or moved with ↑ ↓ to
  where it goes; each type's icon from a grid of fifty, searched by name; Restore Defaults. In
  config.toml as `[inbox.cards]`. Reviewed: works, but the cards' rows didn't look finished.
  - [ ] The rows tidied: the marks first on a row (id, dot, priority, type) in a column of their
    own, so the title, the lines under it and an open card all start at one edge; every tag on the
    second line the same look, each with its icon (Work, the project, PRs, where it came from); the
    title whole unless it alone is too long for its line, the summary taking what room is left (it
    was cut by a fraction of a pixel first); people's circles showing on a picked or open card.
    *Built; waiting on your review.*
- [ ] Accessible and in any language before going on: screen readers work well with Pico; enough
  visual control (more contrast for every theme, colours for every kind of colour blindness);
  every word translatable.
  - [x] Screen readers. The prompt is a combo box over the inbox's list: ↑ ↓ say the row picked
    whole (unread, how soon, its type, title, line, how long ago), whatever parts cards show; an
    open card is described by what it says, each fact's tone in words and each action's key;
    what happens is said as it does (a card arriving, an answer held or taken back, what's left
    as you find or filter, a send). Every control in Settings is named by its label; the windows
    have landmarks and headings; the island in the notch is hidden from them. A fact's tone has
    a mark, not only a colour. axe (WCAG's rules) finds nothing in any view or in Settings.
  - [x] Seeing it: Settings → Accessibility. Contrast (System, as macOS's Increase Contrast says;
    Standard, WCAG AA; More, WCAG AAA with lines and edges at 3:1, the row picked outlined, a
    wider focus ring), for every theme, yours too: a colour is made lighter or darker only as far
    as it must be, keeping its hue. Color blindness (None, Red–green, Blue–yellow): red and the
    accent take hues that kind tells apart (orange and blue; red and cyan), in every theme.
    Motion (System, as macOS's Reduce Motion says; Full; Reduced). Every theme now meets AA as
    it comes: faint text, and some reds and accents, are a little stronger.
  - [x] Every word translatable. Every word Pico shows or says (the inbox, Settings, the menus,
    what a screen reader hears, what's wrong with config.toml or a theme) comes from a catalog,
    one per language, typed as English's (shared/i18n), so a missing one doesn't compile;
    plurals, times and lists are the platform's (Intl). Settings → General → Language: System
    (macOS's preferred languages) or one Pico has. The hub says why it refused by a code, put
    into Pico's words. Written right to left, the windows turn around (start and end, not left
    and right), and what you or the lead wrote reads its own way. Two made-up languages test it:
    accented and longer (nothing plain may be left anywhere), and right to left.
  - [x] Which languages to translate into: none for now, English only (ready for more when wanted).
- [x] Snooze: the pointer over a card shows a Snooze button at its end; its menu offers In 15
  minutes, In 1 hour, In 3 hours, This evening, Tomorrow, Next week (each with its time),
  Indefinitely and Custom… (a dialog: date and time, or a duration; Edit snooze options). The
  options are changed in Settings → Inbox → Snooze. Built: ⌘S snoozes the card picked; Show
  snoozed (display options) shows snoozed cards, faint, with when they come back, and Unsnooze
  brings one back; the hub keeps a snoozed card later and brings it back new on time.
  *Reviewed: the menu, Custom, the Settings rows and the button's place look right.*
  - [x] The menu was too wide: it's as wide as what it says now.
  - [x] Custom… opened glitchily, a small window in the top left first: the closing menu lost its
    place (the card's button vanished under it) and the dialog was centred by a translate its
    opening animation fought. The button keeps its place hidden; a viewport centres the dialog.
  - [x] Settings → Inbox → Snooze: the rows' controls didn't line up; they're columns now, and in a
    narrow window what the menu calls each one sits over when.
  - [x] The snooze button wasn't in the middle of the card's row (at a larger text size): it's
    centred on the row now.
  - [x] Bug: snoozing flashed a panel in the island window's top left: the card (and the button
    the menu was placed by) went at once while the menu faded out. The menu stays where its
    button last was.
  - [x] Indefinitely has an infinity sign where the others have their time.
  - [x] Settings could be made narrow enough to break the snooze rows (what the menu calls an
    option ran into its ×): Settings is never narrower than it lays out at, 760 points at the
    first text size and wider with larger text (as is what's in it).
  - [x] What the menu calls an option stays at its row's end, never dropping under its controls;
    the description and the "Menu now" line are gone.
  - [x] The options are in order again once one is added or changed, soonest first as the menu
    lists them (what's typed, once it's done, so a row doesn't move from under the keys).
  - [x] That jumped too fast: Add option puts a new row at the end to set up, kept (and offered)
    and put in order once it's confirmed (✓ or Return; × throws it away). A row changed is kept
    as it changes but stays where it is until its ✓ puts the list in order.
  - [x] Confirm is a button (the standard primary, as a card's suggested action) that says Confirm, at the bottom left under the row added (in
    place of Add option); a line sets the row being added apart from those kept.
- [x] Settings has no descriptions under its settings: Developer mode's is gone, and Feedback just
  says how many comments.
- [x] Developer mode, turned on in Settings → General → Developer: as much telemetry as we can
  get, to debug and improve the app; ids on what's shown, so a screenshot lets an AI agent find
  the exact card in the db; and a feedback button beside Snooze for comments to go over later,
  never used by the AI agent in the app. Built: ids on every row (and an open card's seq, time and
  state); developer/telemetry.jsonl (hub calls and changes, keys and their latency, clicks,
  popups, card actions, slow frames, errors from every window and process, process metrics; what's
  typed only as "char"); developer/feedback.jsonl, each comment with the card as it was, outside
  hub.db. All on this Mac. README → Developer mode says how to read them.
  Checked against what it has kept on this Mac (since 12 Dec): telemetry, typed keys only as
  "char", feedback with its card; the one error it caught (a pasted screenshot the panel wouldn't
  show) was already fixed in d2914f4.
- [x] Bug: hovering over cards and menus didn't highlight them. A card a click would open is shaded
  as the pointer goes over it (half the picked one's shade); a menu's or list's item is shaded as
  it's highlighted, by the pointer or ↑/↓ (it was shaded only while focused, and the pointer
  doesn't focus it).
- [x] Not wanted: choosing the screen with the notch (the main screen is right), and keeping the
  island open for screenshots.
- [x] Profile like this before every release, to stamp out performance problems:
  `scripts/release-check` runs every check, the budgets and the profiles (three times, the
  median of each), and fails on a broken budget or anything slower than the last release
  (`desktop/profile/baseline.json`, saved with each release by `--save`). A step of
  docs/releasing.md.
- [x] Profile the rest of the app the same way, scrolling long lists included: `bun run profile`
  now covers the inbox in each view (200 requests: shown, typed in, moved through, scrolled by
  wheel and glided end to end, rows arriving) and Settings (categories, mode, theme, the font
  list of every font on the Mac: opened, glided, searched), checked against the budgets in
  docs/model.md. Fixed what it found: the row picked with ↓ went out of sight; every row was laid
  out and drawn when one arrived; the font list made all 190 fonts (and loaded their typefaces)
  as it opened, a fifth of a second; the first move to Appearance built it then.
- [x] Everything ready for updates, so Check for Updates… works once releases start: the updater
  (signed releases only), the release tool, the steps in docs/releasing.md, and a way to try an
  update before then.
- [x] Make sure there are no bugs or dead code, the code is well organized and engineered, follows
  each language's and library's best practices, has no long comments or slop, reimplements
  nothing a library should do, and has clear central architecture docs. Four reviews (the hub,
  the main process and shared code, the inbox, Settings and styles); the bugs and clean-ups they
  found fixed; docs/architecture.md. Bigger refactors listed for you to decide on.
- [x] `/check` (Claude Code), reviewing all the code against docs/checks.md, a list of rules to
  add to. And the refactors the review found: main/index.ts split; each setting described once
  (config.ts FIELDS); one settings subscription per window; shared combobox parts; the hub's keys
  and error codes typed, its CLI on clap; e2e apps always closed; one Pico at a time; the data
  folder watched, not polled.
- [x] The feedback field can get too small: it stays at least four lines tall.
- [x] Choose where the card id shows (Settings → Inbox → Cards, in developer mode).
- [x] The feedback popup stays below its button when the comment gets longer (no jump to the left).
- [x] Show more on a card, ahead of the agents: project, context, subproject; related GitHub
  issues and PRs; the Slack (or other) messages that started it; the people. All on the row,
  arranged in Settings like a shell prompt, on 1, 2 or 3 lines. Stored as entities and links
  (docs/model.md), the message quoted with a link to it.
- [x] Keep the card's buttons (Feedback, Snooze) at the top, beside its first line.
- [x] The age no longer disappears on hover when the buttons aren't where it is.
- [x] Fewer font styles on cards: context, PRs and issues and Slack names as tags like the card id.
- [x] See related PRs and issues together (an issue with the PRs that close it).
- [x] People on cards: circle (stored avatar or initials), pill with username, or pill with full name.
- [x] Accessibility as a section under Appearance in Settings.
- [x] Icons as their own section under Inbox, not part of Cards.
- [x] Restore defaults as a small undo-2 icon next to the section name, everywhere.
- [x] Card spacers: a dynamic spacer (what follows goes to the end) and a one-cell space; no part
  goes to the end by itself.
- [x] People also as circle + username, circle + full name, first name, circle + first name.
- [x] Hover a person for more about them, and open a bigger card with all Pico knows of them.
- [x] Extensions add their own elements (data through the hub) that you enable and place on cards.
- [x] Rename the people style "circle" to "avatar".
- [x] The last card opened no longer stays highlighted after it's closed.
- [x] On hover, hide what's under the card's buttons (nothing else).
- [x] A card's top shifting up as it opens (a tall card scrolled the list past its padding).
- [x] A card opens in place; the list doesn't move up to show it.
- [x] An action on a card to treat what it came from as a threat (prompt injection): the card goes, its sender is reported.
- [x] Feedback leftmost of a card's buttons.
- [x] Settings → Inbox: an option to hide the scrollbar.
- [x] A rightmost button on a card: done, nothing more to do (Done for a note, Dismiss for a decision).
- [x] Popups like a person's for PRs, issues, messages (Slack threads, DMs), projects and contexts; each kind's look its own, to customize later.
- [x] Done uses circle-check-big; ⌘ and ↵ on Save aligned.
- [x] Done uses a plain check.
- [x] /check: the codebase reviewed against docs/checks.md, real problems fixed.
- [x] Rows redraw only what changed; the hub does the work and tells the app when (a shared clock for ages).
- [x] Never pass clicks through the island: a person's card and card popups take every click.
- [x] A hub that dies is started again; Pico opens before the hub answers.
- [x] Super long text kept as files with a reference (Show all); limits on short fields.
- [x] The spotlight panel opens on the pointer's screen, placed each time.
- [x] Adapt to screens, text size and zoom: sizes in rem, icons scale, logical sides.
- [x] Cleanups: LinkOut and card-button shared, the inbox split, e2e helpers shared, unused shadcn removed, Key::Message.
- [x] Multi-line input in the prompt.
- [x] Add files to the prompt.
- [x] Add screenshots to the prompt (pasted, dropped, or taken).
- [x] Dictation, by extensions people install (better dictation models keep coming), or macOS's own.
- [x] @ suggests people, their card showing; the same for adding a file with @.
- [x] An icon to take a screenshot and attach it to the prompt.
- [x] An icon to record the screen and attach it to the prompt.
- [x] Drag and drop a file to attach it.
- [x] A large paste in the prompt turns into a file.
- [x] Link previews in the prompt, as Notion has.
- [x] Taking a screenshot didn't attach it (macOS hadn't allowed Pico Screen Recording): now it says so, with a way to System Settings.
- [x] A Settings tab for Permissions: what's granted and what's needed, with a button to open System Settings.
- [x] Removing Pico from Screen Recording and pressing Open System Settings didn't put it back in the list.
- [x] A screenshot in the prompt showed no picture of itself.
- [x] Open System Settings for Screen Recording opened System Settings and macOS's alert to open it, both.
- [x] A screenshot in the prompt made it taller, and wasn't level with the text.
- [x] Rename the old Pico to Pico Legacy and this one to Pico, signed as the old one is; one GitHub repo for both.
- [x] Open System Settings for Screen Recording still opened macOS's alert and System Settings, both.
- [x] Scrollbars off by default, with a switch under Settings → Appearance → Scrollbar.
- [x] Turn off the old Pico's background processes.
- [x] /check again: the whole codebase reviewed against docs/checks.md, real problems fixed.
- [x] From /check: the hub's catch-up (`since`) without reading the log under its lock.
- [x] From /check: attachments let go when the draft ends.
- [x] From /check: errors across IPC as codes, said from the catalog.
- [x] From /check: Inbox.tsx and Settings.tsx split; only what shows a time redraws with the clock.
- [x] From /check: one content-addressed store for texts and files.
- [x] From /check: one popup surface, link button and shadow colour in the CSS.
- [x] Profile the app and make it faster.
- [x] Make only the inbox's rows in sight (Find, opening a card).
- [ ] Try Tauri instead of Electron, if it would make Pico faster. Not started: the budgets it was
  for pass now (opening a card 16–17 ms, Find 12–21 ms, under 20.8), and Tauri draws with Safari's
  engine (WebKit), whose layout isn't known to be faster; a test of the inbox in WebKit first, if
  wanted, before porting anything.
- [x] Updating the app works without anything crashing, from a release (Restart to Update quits
  Pico, swaps it, opens it again) and from a build here: `scripts/bundle` builds and signs the new
  app apart, asks the running one to quit, puts the new one in its place and opens it.
- [x] Pico's folder is ~/Library/Application Support/Pico, not pico-next. It's Pico Legacy's
  folder ("pico") on a Mac that doesn't tell case apart, so Legacy is retired: its data is moved
  whole to "Pico Legacy" the first time (Pico Legacy.app no longer finds it), then what was in
  pico-next is moved in, the hub stopped first.
- [x] `bun run profile` only for a release, and only once you've said yes: not after every change.
- [x] Import the ideas from the design chats (`pico-ideas.md`) and reconcile them with the plan:
  model.md → The design chats, reconciled. What this Pico keeps, what the chats add, what Pico
  Legacy did that the plan never said, and two questions added to its open ones.
- [ ] From the design chats, yours and not in this Pico yet, each when its feature comes:
  - [ ] A production problem goes ahead of your own message, and Pico says so at once.
  - [ ] Alerts, people asking and a vendor's outage email about one problem are one thread.
  - [ ] Slack, email and other messages as cards with a reply drafted, the ones that need you most
    first.
- [ ] Build the rest of it with several agents at once, what's merged decided by the lead one, without
  asking for decisions (they can be refined later): fast, worked through as a user story where it's
  not clear how something should work ([stories.md](stories.md)), and the code kept healthy as it
  grows (2026-12-23).
- [ ] Make this Pico match Pico Legacy, feature by feature ([features.md](features.md) has the
  order and what's left):
  - [ ] 1. Say it, and Pico does it: the lead, work in Claude Code, questions, permissions and
    results as cards, stopping, trying again. *Built; waiting on your review.*
  - [ ] 2. Finishing work.
  - [ ] 3. Deciding faster.
  - [ ] 4. Seeing the work.
  - [ ] 5. Agents and usage. *Built; waiting on your review.*
  - [ ] 6. Slack.
  - [ ] 7. Notifications.
  - [ ] 8. What Pico knows.
  - [ ] 9. The iPhone.
