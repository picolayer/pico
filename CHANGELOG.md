# Changelog

What changed in Pico, newest first. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html), and commits follow
[Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/).

## [Unreleased]

### Added
- Codex does the work too, beside Claude Code: in its own worktree, asking you for the same things,
  ending with the same card. Settings → Agents says whose account each is signed in to, and picks the
  agent, the model and the effort for Pico's lead and for work (unset, each agent's own default, and
  what that is now). An agent can be kept to some projects.
- How much of your plan is used is by the gear (or how much is left: Settings → Usage), for the limit
  that would stop the next work first; a click shows each limit and when it resets. No agent is run to
  find out.
- Out of usage, work and what you say wait on one line under the inbox, which says until when and lists
  them, and go on by themselves when there's usage again: no cards, nothing to try again. Try Now if
  you have more sooner. Settings → Agents can have it wait for your Resume instead, let another agent
  take over, and keep the last 10 to 50% of each limit for critical work (P0, or P0 and P1); Run Now
  lets a piece of work use it.
- Signed out of an agent, Sign In opens its own sign-in in your browser, and what waited goes on.
- Settings → Usage → Where it went: tokens, cost, the agents' time, yours (reading cards, writing to
  Pico) and how long work waited for you, by project, task or card, over 24 hours, 7 or 30 days.
  Counted from this version on. Codex doesn't say what it costs: that's "—", never a guess.
- Settings → Inbox → Time to undo: how long an answer waits before it counts (none, 3, 5, 10 or
  30 s). It's the hub's (`PUT /v1/settings`), the same on every device; how this Mac's app looks
  stays in config.toml.
- Say it, and Pico does it. What you say goes to Pico's lead, which answers in a few words, starts
  work, adds to work there is, or stops it. Work runs in Claude Code, a piece of work in a repo in a
  git worktree and on a branch of its own, and ends with a card: what it did, its proof (or that
  there's none), its checks, and what could come next, a click each.
- What came of what you said shows under it: Pico's words, each piece of work with where it is and
  for how long, ■ (or ⌘.) to stop it, and why something couldn't be done, with Try again.
- Questions from work are decisions: each option with what it does, what speaks for and against it,
  and whether it can be undone. A command work wants to run is a card with the whole command and any
  signs of harm: allow it once, or its kind for that work.
- Work survives the hub being stopped or killed: it carries on from where its files are.
- docs/features.md: what Pico Legacy did, what's here, and the order the rest is built in.
- Settings → Permissions: what macOS allows Pico (Screen Recording, for screenshots and
  recordings; the Microphone, for dictation installed in Pico), as macOS says it now, with Allow…
  (macOS asks, the first time) or Open System Settings, at the right place, to change it.
- The prompt takes more than a line: ⇧Return starts another (Return sends), and it grows to about
  ten lines, then scrolls; ↑ and ↓ move through its lines before the rows.
- Files go with what you say: by the paperclip (a file picker), dropped anywhere on Pico, pasted,
  or with `@` and part of their name (Spotlight, in your home folder, newest first). Each is a chip
  in the prompt, with a picture of it under the pointer, and goes to the hub as it's attached
  (`PUT /v1/files`, kept in `files/` by its SHA-256, up to 1 GB; `GET /v1/files/{hash}`). What you
  said shows its files. Something said with files can be only the files.
- A screenshot and a screen recording by the prompt's camera and video buttons, with macOS's own
  tool (part of the screen or a window; the recording stops from the menu bar), attached when
  done. Pico stays where it is meanwhile.
- `@` and a name suggests people (by any of their words, any case or accent) with their card
  beside the list, then files; Tab or Return takes one. A person taken is a mention: their name in
  what's sent, and who's meant (`about`) with it.
- A long paste (20 lines, or 2,000 characters) goes along as a text file rather than into what you
  say.
- A link pasted is a chip with its page's icon and title (read without cookies; a PR or issue
  Pico knows, by its own name), its page under the pointer; it's sent as its address.
- Dictation by the microphone: macOS's own, or one you install, since better models keep coming. A
  file in the data folder's `dictation/` (`whisper.toml`: a name, and the command that turns a
  16 kHz WAV, `{audio}`, into text) adds one; Settings → Inbox → Dictation (`[inbox] dictation`)
  picks it. Pico then records until the button's clicked again (Esc drops it) and puts what was
  said where the caret is.
- Long texts: a message, something you said or a card's paragraph past 4 KB is kept by the hub as
  a file (`texts/` in its folder, `GET /v1/texts/{hash}`), and cards show its start with Show
  all, which brings the rest. Names, titles, ids and links have limits, and refuse control and
  direction-changing characters; a text past 1 MB is refused.
- Pico adapts to the text size and zoom throughout: sizes are in rem from one scale, icons grow
  with the text, and every side is start or end, so right to left turns it all around.
- Popups for everything on a card, as for people: a PR or an issue (how it stands, its checks,
  what it closes or what closes it, a link), the message it came from (who said it where and when,
  quoted, a link), its project (path, parts, how many cards are about it, a link) and its context.
  One popup for every card, each kind drawn by its own part, to be made its own as it grows.
- A card's rightmost button (a check) puts it away, nothing more to do: a note's Done, a decision dismissed
  without choosing (held for Undo like any answer). The buttons are one row: Feedback, Report,
  Snooze, Done, each there only when it applies.
- Settings → Inbox → Scrollbar (`[inbox] scrollbar`): off, the inbox still scrolls, with no
  scrollbar drawn.
- Report as a threat: a shield beside a card's buttons, under the pointer, for what someone said
  to steer Pico (a prompt injection, say). The card is answered as a threat (Undo takes it back
  while it's held) and goes; whoever said what it came from is reported, by the hub's own count:
  their avatar is ringed in red on every card, and their popup and card say so.
- Extensions: a program tells the hub what it is and the fields it offers (an `extension:` entity,
  each field a tag, text or a progress bar) and sets them on cards (`POST /v1/cards/{key}/fields`,
  with a tone and a link). Each field is a part in Settings → Inbox → Cards, off until you place
  it on a line; an open card lists every field. No extension's code runs in Pico. The demo has a
  CI extension.
- A person on a card, under the pointer, says who they are (their circle, name and role, and who
  they are on Slack, GitHub…, each a link); More about them, or a click, opens their own card: all
  Pico and its agents have learned of them, each fact with where and when it came from, and the
  cards in the inbox about them, any of which it opens. People in the hub can carry a `title`,
  `accounts` and `facts`.
- Spacers and spaces on cards (Settings → Inbox → Cards → Add spacer, Add space): a spacer sends
  what follows it to the end of its line, a space moves it by a cell; as many of each as you like,
  moved like parts and removed by their ×. Nothing goes to the end by itself any more: cards first
  look as before, with a spacer before the age.
- People can also show by first name, and with their avatar in the tag (avatar and username, full
  name or first name).
- People on a card show as avatars (their picture, `avatar` on a person, or their initials), or
  as tags with their username or full name: Settings → Inbox → Cards → People
  (`[inbox.cards] people`).
- Related PRs and issues show together: a PR names the issues it closes (`closes` on a ref), and a
  card shows each issue with every PR that closes it, in one tag on its row and, open, the issue
  with its PRs under it, whether the card names the issue, the PR or both.
- Cards show what they're about: their context, project (a subproject as a path, platform ›
  auth), PRs and issues with how they stand, where they came from (a Slack channel, say), and the
  people. Opened, a card quotes the messages it came from, with a link to where each was said, and
  lists its PRs and issues and the people in full; links open in your browser (web pages only).
- Cards have one to three lines, arranged in Settings → Inbox → Cards as a shell prompt is: how
  many, and which parts go on each (drag a part, or ↑ ↓ on its handle, past where a line starts).
  New cards look as before on the first line, with what they're about on a second.
- The hub keeps what cards are about: people, projects and their subprojects, contexts (work,
  personal), PRs and issues, each under its own key (`POST /v1/entities`), and the messages cards
  came from, as they were said (`POST /v1/heard`, or what you said in Pico). A card names them in
  `about` and `from`; a PR claimed again (merged, say) changes on every card about it.
- Developer mode (Settings → General → Developer, `[developer] enabled`): every row shows its id
  (`c34`: the card hub.db's event 34 put up), and an open card its seq, when it went up and where
  it stands; a log of what Pico does (`developer/telemetry.jsonl`: hub calls and changes, keys
  and how soon they showed, clicks, popups, card actions, slow frames, errors from every window
  and process, process metrics); and feedback on cards beside Snooze (`developer/feedback.jsonl`,
  with the card as it was), kept apart from what Pico's lead reads. All of it stays on the Mac.
- Snooze: the pointer over a card shows a button at its end (⌘S for the card picked) whose menu
  offers when it comes back, soonest first, each with its time (In 15 minutes, In 1 hour, In 3
  hours, This evening, Tomorrow, Next week), then Indefinitely and Custom…: a day from a calendar
  at a time, or a while from now. Snoozed, a card is out of sight until then and comes back new;
  Show snoozed (display options) shows them, faint, with when, and Unsnooze brings one back. The
  hub keeps it (`later`, as docs/model.md has it) and brings it back on time, after a restart too.
- Settings → Inbox → Snooze: the options every snooze menu offers, `[inbox.snooze] options`: each
  in an amount of time or a day at a time of day, with what the menu calls it and when that would
  be now; add, remove, restore the first ones.
- Every word Pico shows or says comes from a language's catalog (`desktop/src/shared/i18n`): the
  inbox, Settings, the menus (Electron's own items too), what a screen reader hears, and what's
  wrong with config.toml or a theme. Settings → General → Language (`[app] language`): System,
  macOS's preferred languages, or one Pico has. Written right to left, the windows turn around,
  and what you or the lead wrote reads its own way.
- Settings → Accessibility: Contrast (System follows macOS's Increase Contrast; Standard is WCAG
  AA; More is WCAG AAA, with lines and edges at 3:1, the row picked outlined and a wider focus
  ring), Color blindness (red–green or blue–yellow: red and the accent take hues it tells apart)
  and Motion (System follows macOS's Reduce Motion; Full; Reduced). Every theme follows them,
  your own too; `[accessibility]` in config.toml.
- Screen readers: the prompt is a combo box over the inbox's list, so VoiceOver says the row ↑ and
  ↓ pick, whole (unread, how soon, type, title, line, how long ago) whatever parts cards show; an
  open card is described by what it says and the key for each action; what happens is said as
  it does (a card arriving, an answer held or undone, how many rows show as you find or filter,
  a send). Settings names every control by its label, and its window by the category shown.
- A fact's tone shows by a mark (✓ good, ! a problem) as well as by its colour.
- Settings → Inbox, for everything about the inbox, and in it Cards: how a card looks. A card as
  the inbox draws it, changing as you do; every part of its row (unread dot, priority, type icon,
  title, summary, age) with a switch, dragged by its handle (or ↑ ↓) into any order; each type's
  icon, from a grid of fifty searched by name; Restore Defaults. Written to config.toml as
  `[inbox.cards]`; the inbox and its Type filter follow it at once.
- The inbox's controls, as Linear's, beside the prompt in every view: Show unread only; Filter
  (⇧⌘F), an "Add filter…" menu of fields (Type, Priority), each a submenu of checkboxes, both
  filterable as you type, the filters on shown as chips under the prompt (a click changes one, ×
  takes it off, + adds another); and Display options (⌘G): ordering by priority, newest or
  oldest, grouping by priority or type, unread first. Kept on this Mac.
- Find in inbox (⌘F): every word typed narrows the inbox, in what cards say too; Return goes to
  what it found, Esc clears it, then closes it.
- Linear's priority marks lead each card: one, two or three bars for low, medium and high, a red
  square with "!" for urgent.
- Cards: the only things that ask for your attention, above what you've told Pico in the panel,
  the window and the island. A note is something to know (Done puts it away); a choice waits on
  your answer (its options, the one Pico suggests, and why). Each has a priority (P0 urgent to P3),
  a title, a line, and text and facts. Most urgent first, choices before notes, then newest; a dot
  while it's new, until it's opened on any device.
- Keys for cards: ↑ ↓ pick, → or Return opens one inline, Return takes its suggestion (a note's
  Done), ⌘1–⌘9 take any option, ← or Esc closes it. A click opens it, its buttons answer it.
- An answer is held for 5 s: the card folds into what you did, with Undo (or ⌘Z) and a fuse
  running down; then it counts, and the card goes. The hub keeps all of it in its log, closes held
  cards on time (and, after a restart, any whose hold ended meanwhile).
- The hub's API puts cards up (`POST /v1/cards`) and does with them what you do (`…/open`,
  `…/answer`, `…/undo`); `pico-hub card FILE` and `pico-hub demo` put cards up from the command line.
- Settings → Appearance → View: Pico opens as the spotlight panel, a window or the island, one at a
  time (`view` in config.toml). The hotkey, the Dock icon and Open Pico all open the one picked.
- The window: a Mac window with a sidebar like Linear's (the inbox; Settings' icon at the bottom)
  and the inbox beside it. The sidebar hides with its button or ⌃⌘S, and stays as you left it.
  While the window is up Pico is a normal app with its menu bar, even with the Dock icon off;
  closing it hides it, and the hotkey brings it back or puts it away (Settings stays open).
- The island: Pico out of the notch. At rest it's the notch, and a click on it opens it; open, it
  grows out of the notch into the prompt and the inbox (in 0.26 s, never past its size), black
  whatever the mode, as tall as what it shows, and goes back in with Esc, a click elsewhere or
  the hotkey. On a screen without a notch it drops from the middle of the top edge. Its window
  stays on screen, see-through, the pointer going through it but over the island. A small Swift
  helper, `pico-screens`, tells the app where the notch is.
- The event log refuses to change or delete an event, in the database itself, whatever writes
  to it.
- A File menu with Close Window (⌘W), which closes Settings.

### Changed
- Pico's folder is `~/Library/Application Support/Pico`. Pico Legacy's data, which was there (the
  same folder on a Mac that doesn't tell case apart), is moved whole to `Pico Legacy` the first
  time, and what Pico kept in `pico-next` is moved in, its hub stopped while it moves.

- An open card says first what it's about, as wide as the card; then its facts, messages, PRs and
  issues and people under tabs, each an icon and how many it holds, one open at a time; then what
  you can do: each option a button as wide as the card with its words whole, the suggested one
  edged and tinted in the accent and saying why. Nothing on its row is shown again. A note's Done
  is as wide as its words.
- A card's rows line up: its title, the lines under it and its body start at one edge, after its
  marks; every tag under the title looks the same, each with its icon; the title shows whole
  unless it alone is too long, the summary taking what room is left.

- Faster: Settings moves between categories with a third of the work (its controls are made once,
  not again at every move), ↑ and ↓ in the inbox no longer sort every row again, and the app's
  code is minified (2.2 MB to 1 MB), so a window opens about 10 ms sooner.
- Faster: the inbox makes only the rows in sight, so it costs the same however many there are.
  Find shows each key in half the time (about 15 ms, was 30), a card opens sooner, the inbox
  shows in the spotlight in about 13 ms (was up to 57), and scrolling drops no frames.
- No scrollbars at first, anywhere (everything still scrolls). Settings → Appearance → Scrollbar → Show scrollbars brings them back, in the inbox and Settings alike (`[appearance] scrollbars`, was `[inbox] scrollbar`).
- The app is **Pico** now (bundle id `com.picolayer.Pico`), and the old one Pico Legacy. It's signed
  with Pico's Developer ID, hardened, so macOS knows each build as the same app and what it
  allowed Pico (Screen Recording) lasts. Its windows' own data is in Pico's folder
  (`pico-next/electron`), never Electron's by the app's name, which is Pico Legacy's folder.
- A card's buttons, from the right: Snooze, Report as a threat, then Feedback (developer mode's),
  leftmost.
- Settings: Accessibility is a section of Appearance; the card icons are their own section of
  Inbox (Icons); and a section's way back to its defaults is a small ↺ by its name (Cards, Icons,
  Snooze), shown when there's something to restore, each restoring only its own.
- A card's context, PRs and issues and source are tags drawn as its id is: one size, outlined,
  in the quieter text colour; a PR or issue's state shows on its mark only.
- In developer mode the card id is one of a card's parts (Settings → Inbox → Cards, `"id"` in
  `[inbox.cards] show`): moved or hidden like the others. Outside developer mode it isn't listed.
- The hub says why it refused a call as JSON, a code and its sentence
  (`{"code": "not_found", "message": "…"}`), for clients to put in their own words.
- Every theme meets WCAG AA as it comes: faint text (summaries, ages), and some themes' reds and
  accents, are drawn a little stronger where they weren't clear enough. Colours change only in
  lightness, so each theme keeps its look.
- A card's keys (⌘2) are drawn in their button's colour, not faded.
- Choice cards are called decisions (in the Type filter, its chip, and grouped by type), each
  marked with a signpost; a note is marked with a scroll of text.
- With the Dock icon off, Pico is never in the Dock: Settings and the window open without Pico's
  menu bar (before, it showed in the Dock while either was open, to have the menu bar).
- The typing caret is 2 points wide (Chromium's is 1; the prompt draws its own), in the accent
  colour, blinking as a Mac's does.
- Settings' pages are no wider than 640 points, in the middle of a wide window.
- The window and Settings are framed: the sidebar on the window's ground, what's open in a
  rounded panel inset from the window's edges.
- Code review of the hub and the app: dead code gone, shared types defined once, the hub's API
  calls all off its async threads, React's hook rules checked by the linter.
- A card is new only while it's up (`"new"` sits with `"state": "up"`; an answered card has none),
  and the hub's health says only its version (`ok` is gone: that it answers says it's up).
- The messages between the app's windows and its main process are typed by one map
  (`src/shared/ipc.ts`): a name spelled differently on the two sides doesn't compile.
- The caret blinks by itself: its blinking no longer draws the prompt's field again (typing on
  screen: 6 ms at the 95th percentile, from 7 to 10).
- The caret no longer has the page laid out on every key: the field is measured when its size or
  style may have changed, and each key measures only the text.

### Fixed
- Each category in Settings opens at its top, not as far down as you'd scrolled in the last one.
- The font picker has every font at once, not after some seconds on a busy Mac, and Pico quits at once
  with Settings open: macOS is asked for their names, where every font was read.
- A file the hub wouldn't keep is named when what you said can't go ("couldn't attach dot.png (it
  was too big for the hub)"), instead of only "the hub couldn't keep it".
- A long text or file the hub no longer has says so, not "that card is gone"; the hub's other
  refusals, and a dictation that isn't installed, are said in Pico's language; an unreadable event
  from the hub no longer makes the app look for another hub.
- The hub catches a client up without reading its log: coming back after a long time no longer
  holds up everything else (catching up from the start of 100k events: 142 ms → about 15 ms).
- What the prompt attaches is let go once what you said is sent or the prompt is cleared: a pasted
  picture's bytes are no longer held for as long as the window is open. (Undo no longer brings
  back what was sent.)
- The inbox no longer draws itself again every 30 seconds: only what shows a time does.
- A screen reader hears which permission each Allow… and Open System Settings button is for, and
  the font and icon pickers' search fields are named.
- Settings → Permissions → Allow for Screen Recording, or a screenshot macOS refused, now counts as
  Pico having asked: the next Open System Settings opens it at once, not a second, silent ask.
- A config.toml written before scrollbars moved to Appearance (with `scrollbar = true` under
  `[inbox]`) reads again, instead of every setting falling back to its default.
- A setting refused is said in Pico's language; so are a long text that couldn't be shown in full,
  and the names of pasted pictures, files and long pastes.
- The first-run hotkey steps aside for Pico Legacy (alt+shift+space when it's installed), no longer
  for Pico itself.
- A theme file whose `dark` or `light` isn't a table says so; a page title with `&constructor;`
  shows as written.
- "More about…" on a person's card points the right way right to left.
- The hub counts a file or mention named twice once toward the limit of 20, as its API says, and
  says a file's limit in the unit that fits it (not "at most 0 MB").
- A token file the hub can't read is reported instead of replaced, which would lock out the app.
- Open System Settings for Screen Recording is one way there, never two: the first time, Pico asks macOS (whose alert goes to System Settings); after that, it opens System Settings itself.
- A file in the prompt sits in the line as a word does: the prompt no longer grows taller for it, and its name is level with the words beside it.
- Open System Settings for Screen Recording no longer opens it twice (Pico, and macOS's own alert): when macOS shows its alert, Pico leaves it to it.
- A picture attached to the prompt (a screenshot, a paste, a drop) shows in it again, not as a broken image: the page's rules hadn't let its picture load.
- Open System Settings for Screen Recording now puts Pico in the list: macOS lists an app only once it asks, and a removed or rebuilt Pico hadn't.
- A screenshot or recording macOS doesn't let Pico take no longer does nothing without a word: it
  says Pico can't see the screen, with a way to System Settings to allow it. Dictation that
  can't hear you, or fails, says so the same way, under the prompt's buttons.
- In the island, a person's card and a popup over a card take every click while they show:
  none goes through to the app underneath. A person's card closes with the other popups, when
  Pico goes away or the island folds back.
- A hub that dies is started again, and the inbox fills in again; Pico opens at once, without
  waiting for its hub to start.
- The spotlight panel opens on the screen the pointer is on, placed afresh each time, so a screen
  unplugged or rearranged never leaves it out of sight.
- A hub change draws again only the cards it changed, not every card (each row reads the time
  itself).
- A PR's failing checks show red, not green.
- The app: a hotkey or table named like a JavaScript built-in (`alt+constructor`, `[constructor]`)
  in config.toml is refused with the usual message instead of breaking the settings; config.toml
  unreadable at launch no longer leaves Pico without its hotkey and menu bar icon; a message sent
  just before the hub restarted no longer shows twice; a card opened from a person's card is
  marked read; ⌘1–⌘9 work on any keyboard layout (AZERTY's digits too), as ⌃⌘S does on non-Latin
  ones; a card's buttons opened from the keyboard (⌘S) keep clear of its parts as under the
  pointer; saving feedback twice quickly saves it once; a person's accounts can be reached with
  Tab in their card.
- Right to left: the open card's body, quotes, the window's frame, find and Settings' switches
  turn around; a card's buttons keep the room they need on the left.
- The hub: telling it again what it knows of a person reported as a threat no longer logs them
  anew each time, and answers with its own count; a threat's close and its reports are logged
  together or not at all; an extension's field is refused if its value doesn't fit how it's drawn
  (a bar without its progress), or if what set it isn't an extension. A hub that hangs no longer
  blocks `pico-hub card` and `demo` forever.
- ⌘ and ↵ on the feedback popup's Save line up (both drawn as icons).
- A card opens where it is: the list no longer scrolls to bring an opened card into view (↑ and ↓
  still keep the picked card's first row in sight).
- A card opening taller than the list no longer shifts the list up by its padding; it stays where
  it was, and after it closes.
- Under the pointer, whatever the buttons (Snooze, Feedback) would cover on a card's first line is
  taken out, and only that; the title and summary shorten to end before them instead.
- A card closed is no longer left picked (shaded); ↑ or ↓ then picks it again, so the keys go on
  from where you were, and Esc forgets it.
- Under the pointer, a card's age gives way to Snooze only when it ends the first line; when
  something else does, the line makes room for the buttons instead.
- On a card of two or three lines, Snooze and Feedback sit beside its first line, not between lines.
- The feedback field can't be dragged smaller than the four lines it opens with.
- The feedback popup stays under its button as its comment grows, no taller than the room there,
  instead of jumping to the side.
- Snoozed cards and held answers come back on time after the Mac sleeps (they were late by the
  time asleep).
- Settings no longer breaks config.toml when a list in it is written over several lines, and
  won't write a value that would make it unreadable.
- Pico finds the hub again if it wasn't running at first or restarted; one that can't run is
  reported, not a crash. A second hub can't start on the same folder.
- Clicking Ordering or Grouping in Display options no longer picks a value; clicking Amount in
  Custom snooze no longer lowers it. ⌘Z works on every keyboard layout.
- Text in Settings' fields follows the text size; clearing the hotkey field puts it back.
- A primary button under the pointer kept its label as clear as WCAG AA asks: it faded, and its
  label fell to 3.75:1.
- Hovering over a card or a menu's item highlights it. Cards had no hover shade, and items in
  menus and lists were shaded only while focused, which the pointer doesn't do.
- The island, opened by the hotkey just as Pico started, could stay in the notch: its page
  wasn't listening yet. Pico now waits for it.
- In the island, a filter's values open to the right of the "Add filter…" menu, as menus do: they
  opened back over it, on the left, for want of room in the island's window.
- Esc in a popup (filters, display options) closes only the popup; it also put the island or the
  panel away. ↓ and ↑ in a menu move in the menu, no longer the pick in the inbox behind it.
- A popup over the island (display options, filters) closes as the island goes back into the
  notch, or as Pico loses the keyboard: it stayed on screen, and the island's window kept taking
  clicks where it was.
- With Show unread first (or unread only), an unread card you open keeps its place until you
  close it (or open another), instead of moving away as it's read.
- Two changes written at the same moment could reach a client in the wrong order, and it then
  dropped one; the hub now sends each change while it still holds the log.
- The Undo fuse jumped ahead when its row was drawn again (a pick, the time moving on).
- "Up to date, as of …" in Settings moves on by itself.
- The island closes at once on any click outside it. Opened by a click a second time, a click
  outside left it open: a click on the notch makes Pico the app in front, and Electron then drops
  macOS's word that the island lost the keyboard. It now also closes as Pico stops being the app in
  front, and on a mouse button going down away from it.
- No dark outline round the window and Settings in a light mode while macOS is dark: macOS draws
  Pico's windows (their edge, menus) in Pico's mode, not the system's.
- The island's motion: nothing dropped or late (profiled on screen, frame by frame, with
  `bun run profile`). The compositor moves its outline, curves into the top edge included, so
  the page can't hold it up and the curves never come apart from it; what it shows stays still
  inside, so nothing wobbles. No jiggle at the end of closing (the keyboard goes back to your app
  through an invisible window, not by taking the island's away and back, which showed an old
  frame and a shadow). Its top corners are never square. It starts moving within a frame of the
  hotkey. The caret blinks by a timer, twice a second, instead of having the page draw every frame.
- The sidebar's button beside the window's buttons takes clicks.
- The row picked with ↑ and ↓ stays in sight; it went past the bottom of the list unseen.
- The font list opens in about 35 ms instead of a fifth of a second, and scrolls without a dropped
  frame: only the fonts in sight are made, and their typefaces loaded (virtualized, with Base UI's
  combobox and TanStack Virtual).
- Moving between Settings' categories is at once, the first time too: each is made up front and
  shown or hidden.
- A request arriving no longer lays out and draws every row: rows out of sight wait until they
  scroll into it.
- `bun run profile` profiles the whole app on screen against the budgets: the inbox in each view
  and Settings, as well as the island.
- The island stays at the notch when you switch desktops (its window in a space of its own above
  every desktop, as the previous Pico did) and in Mission Control.
- The island opens when the pointer rests on the notch, and closes as it leaves unless you're
  typing in it; Settings → Appearance → Island → Opens switches it to a click.
- A click on the notch again (the black band along the open island's top) puts the island back,
  as Esc does.
- The island stays shut while Mission Control is up (and closes if it comes up), so the pointer at
  the top of the screen picks a desktop, not Pico.
- Settings → Appearance → Island (shown with the island as the view) → Without a notch: what stands where the notch would be on a screen
  without one: a notch, a pill (the default), or nothing until the pointer touches the top there.
- A Settings gear at the end of the prompt in the panel and the island: Settings is a click away
  even with no Dock or menu bar icon.
- The island follows the theme and mode: the theme's panel inside the island's black, which stays
  as its frame. Its list has no scrollbar.
- `scripts/release-check`, run before every release: every check, the hub's budgets and the
  profiles (three times), compared with the last release's numbers; it fails on anything slower.
- An error dialog ("Cannot read properties of undefined (reading 'config')") when the system's
  appearance changed while Pico was starting. In tests, an error in the app now fails the test
  instead of showing a dialog.
- Switches sit in the middle of their rows (they sat on the text baseline, 1.5 points high).
- Clicking a switch (or any setting) no longer makes Settings blink: the Dock icon was shown again
  on every change, and Electron does that by activating the Dock for a moment, which took the
  window's focus for a frame. It's now only touched when it changes, and a setting already so
  isn't written again.
- Settings gets Pico the menu bar (top left): clicking it makes Pico the app in front, even with
  the Dock icon off (while Settings is open Pico is a normal app, since macOS gives a
  menu-bar-only app no menu bar). Electron no longer turns Pico into a menu-bar-only app for
  showing the panel over full-screen apps. The panel stays as Spotlight is: it takes the keyboard
  without switching apps, so the menu bar stays with the app you're in.
- The arrow cursor over buttons and controls, as in Mac apps; the hand only over links.
- The switch's knob sits evenly inside its track (2 points all round) with concentric corners,
  from square to pill, instead of pressing against the track's edges.
- No flicker when switching theme or mode: everything changes in the same frame (controls no
  longer animate their colours behind the rest), a change made in Settings is applied once (the
  file watcher no longer applies it again), and the window's background is only touched when it
  changes.
- No white flash when Settings opens or closes: its window has the theme's background from the
  start (and when the theme or the system's appearance changes), and shows once it has drawn
  itself in the theme.

### Security
- A window can no longer be navigated away from its page (a file dropped on it replaced the page,
  with Pico's API still reachable from it), nor open others.
- A setting sent from a window is written only if it's a string, a yes/no or a number.

### Added
- Theme **nord**, in Nord's official colours (nordtheme.com): Polar Night and Snow Storm for
  backgrounds and text, Frost for the accent, Aurora for red.
- Themes **ink** (a dark slate) and **paper** (a warm paper), after the two sides of sanrok.com;
  paper replaces the earlier amber one of that name.
- Search at the top of Settings' sidebar (⌘F): it finds settings in every category, under their
  category's name; Esc clears it.

### Changed
- The theme picker is a dropdown: each theme's name (capitalised) with its palette just after it,
  in the current mode. It's as wide as the longest name needs, so it keeps its size.
- The font picker has a search field at the top of its list, which is about a dozen fonts tall,
  each font's name drawn in that font. It opens with the chosen font in view; typing highlights
  the first match and Return picks it.
- Every dropdown opens below its button (not over it), its text in line with the button's. The
  size picker is only as wide as its numbers, and lists scroll without a scrollbar, like a Mac
  menu (with arrows at the ends, apart from the font list).
- Settings show a label and a control, with no explanation under them (a setting that needs one
  shouldn't be a setting); where updates stand shows beside Check Now. Mode comes before Theme.
- Dropdown lists sit inside their popup with room around the highlighted item, its corners
  following the popup's.
- Font and size are pickers side by side in Settings: the font from the families installed on
  this Mac (System first), the size from 10 to 24 points.
- Corners are no longer settings: the defaults look right, and per-element corners can come back
  if they're needed (`radius` and `[appearance.radii]` are gone from `config.toml`).
- The app's controls are shadcn's (the compact `base-mira` style, on Base UI, with Tailwind), as
  T3 Code's are: switches, the Mode choice, buttons, fields. Themes, font and corners still drive
  everything: shadcn's tokens are made from Pico's, the Controls corner rounds its buttons, fields
  and switches (the switch's knob concentric), and the controls scale with the text size.

### Removed
- The GPUI desktop app (`crates/app`), with the updater and release tool made for it
  (`crates/update`, `crates/release`) and its scripts: the Electron and React app in `desktop/`
  replaces it (docs/compare.md). Releasing and updates are planned for Electron
  (docs/releasing.md).

### Added
- **Pico React** (`desktop/`): the desktop app again in Electron and React, over the same hub and
  `config.toml`: the panel, Settings, Dock and menu bar icons, menus, hotkey, themes, corners and
  update status, with the GPUI app's tests ported (27 unit, 12 end to end against the real app
  and hub, windows hidden). `script/compare` measures both; results in docs/compare.md.
- `PICO_DIR` and `PICO_HUB_PORT` run the GPUI app over other data; `PICO_TRACE_FILE` logs how
  long rows from the hub took to be drawn, in both apps.
- **Menus as Mac apps have them.** The app menu: About Pico, Check for Updates…, Settings… (⌘,),
  Services, Hide Pico (⌘H), Hide Others, Show All, Quit Pico (⌘Q). The menu bar icon's: Open
  Pico with its hotkey beside it, Check for Updates…, Settings… (⌘,), Quit Pico (⌘Q).
- **Updates**, ready for the first release: Check for Updates… looks for a new version (Settings
  shows how it goes), and while `[updates] automatic` is on (the default) Pico looks every few
  hours and downloads in the background; Restart to Update installs it. A download is taken only
  when it's signed with Pico's release key and holds this app at the version announced. Until the
  first release there's nothing to check, and Pico says so. `script/try-update` tries a whole
  update on this Mac; docs/releasing.md says how releases are made.
- `pico-release`: makes the release key, and packages a built app as an update (the zip, its
  signature and `latest.json`).
- The hub can be asked to stop (`POST /v1/stop`): it finishes what's under way and ends its
  streams. An app finding a hub of another version running replaces it with its own.
- **Settings window** (⌘, from the app menu, or Settings… in the menu bar icon's menu): categories
  on the left, General and Appearance, their settings on the right. Every change is written into
  `config.toml`, keeping your comments, and applies at once; a mistake in the file shows at the top.
- **Themes**: pico, graphite, indigo and paper, each light and dark; `mode` picks light, dark or
  the system's. Your own go in `themes/<name>.toml`, starting from a built-in one (`base`) and
  changing only the colours you name; they reload when saved.
- **Font and size**: `font` (any installed font, or the system's) and `font_size` (10–24 points);
  the prompt and small text scale with it.
- **Corners**: from square (0) to a pill (`"full"`), for everything (`radius`) or per element
  (`[appearance.radii]`: `window`, `row`, `control`, `badge`).
- **Settings in `config.toml`** (beside the hub's files), written with the defaults and what each
  does the first time Pico starts; edits apply at once, and a mistake shows in the panel while the
  last good settings stay: `hotkey` (e.g. `"alt+shift+space"`), `dock_icon`, `menu_bar_icon`.
- **In the Dock and the menu bar** by default, each one off with a setting; a click on the Dock
  icon opens the panel. `script/bundle` builds `Pico Next.app` (its own name, icon and bundle id).
- **The spotlight panel** (feature 1): ⌥⇧Space (⌥Space once today's Pico is gone) opens a floating
  panel over everything, on every Space, with no Dock icon; a menu bar icon opens it or quits.
  What you type and send with Return shows at once and is kept by the hub, newest first, with how
  long ago. Esc clears what you typed, then puts the panel away; so does clicking elsewhere. ↑ and
  ↓ pick a row. Light and dark follow the system.
- **The hub**: an append-only event log (SQLite), the view built from it, and an HTTP API on this
  Mac behind a token: the view, what you say, and a live stream of changes that resumes from a
  cursor. Started by the app when it isn't running; it keeps running after the app quits.
### Changed
- Text fields (the prompt, Settings) grow with the text size: their line, and the caret at 85%
  of it, follow the font instead of a fixed 20 points.
- The panel is drawn by Pico alone, without macOS's window frame: its corners follow the Panel
  setting (square to round), there's no dark outline around it in light mode, and its shadow is
  Pico's own: close and faint, following its corners.
- Corners: "full" makes one-line things pills (rows, controls, badges) and rounds the panel and
  boxes only as far as 24 points, instead of bulging them into ovals. Boxes (groups of settings,
  cards) are a corner setting of their own. Shapes inside shapes are concentric: a switch's knob
  follows its track.
- Settings: a stepper's − and + stay where they are as its value changes, and line up from row
  to row; reset sits to their left. A corner that follows the one for everything says so
  ("· all"). The theme cards' colour strips keep inside their rounded ends.
- The panel shows and goes at once, with no fade.
- What you send shows as sent straight away; its row says "sending" only if the hub takes over a
  second (before, "sending" flashed for a moment every time).

### Also added
- How we write Rust (docs/rust.md), enforced by workspace lints: no unwrap outside tests, explicit
  ref-counted clones, no unsafe outside one documented module, tracing instead of prints.
- Behaviour, end-to-end and budget tests, and benchmarks. On 100k events: saying something takes
  42 µs, reading the view 7 µs, catching up 28 µs, starting the hub 61 ms (95th percentile).
