# Changelog

What changed in Pico, newest first. Each release's section is its GitHub release's notes.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html) (`0.y.z` while it's young, `-alpha.N`
while it changes fast), and commits follow
[Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/). See
[CONTRIBUTING.md](CONTRIBUTING.md).

## [Unreleased]

### Added
- **Threads**: everything about one thing together, in the order it happened: what started it (what you asked, a Slack message, something Pico was due to do), the work, what Pico said, and each card and decision with what became of it. An open card or decision shows what came before it in its thread ("Earlier in this thread"), with the whole thread a click away. Linked from what's stored, never guessed by the model (`GET /v1/threads`, `GET /v1/threads/{key}`). Mac and iPhone.
- An alternative layout, **Now and Threads** (Settings → Appearance → Layout, per device; Tabs stays the default). Now is the inbox, with a line for the work going on; Threads lists every thread, filtered by how it stands (needs you, working, done) or who started it (you, others), with find.
- The UI Lab plays: click or hover and things happen as in the app, then reset (a card folds into its Undo line and counts down, the prompt's Sent chip takes your words back, menus open, switches switch). The island has previews: the Mac's beside the notch, and the iPhone's Dynamic Island and Lock Screen, in each state, disconnected too.
- Take back what you send from the prompt: it waits a few seconds, with a chip at the start of the prompt counting down ("Sent · 4 s"). Click it (iPhone: tap), or press ⌘Z with nothing typed, and it's back in the prompt with its files. Settings → Contexts → Take back → What you tell Pico turns it on or off; it's on if everything already waited.
- The UI Lab (docs/ui-ideas/catalog.html): every part of the app, today's version shown, in a grouped menu on the left; a whole-window preview of each idea on click (Mac or iPhone); Undo split into card decisions and sending from the prompt; Auto, Light and Dark.
- In developer mode, say what's off about a card without putting it away: **Feedback** on the open card (iPhone: More → Feedback…). It's kept with the card as it was, to go over later with an agent and mark dealt with (Settings → Developer; `GET/POST /v1/feedback`, `PUT /v1/feedback/{id}`). See docs/feedback.md.
- A phone number someone sends is a link that calls (FaceTime, or your iPhone), with a button to copy it; on the iPhone a tap asks Call or Copy. Numbers written with their country code count too.
- People on cards are pills: who sent it, who else is in its conversation, and whom it names. Hover over one (on the iPhone, touch and hold) for their position, Slack handle and GitHub login; click it for all Pico knows about working with them: their goal and what they're after now, what they work on and know, how they like things, how you write to them, what you can hand them and what they hand you, and what they may do where. Edit any of it. Pico learns it as it goes (`remember_person`), and goes by it; what someone may do it takes only from your own words. The daemon keeps Slack's directory (`GET /v1/people`).
- Someone named only in a card's text ("Sync with Nadir") counts as involved: a full name, an @handle, or a first name only one person in Slack has.
- A PR's linked issues show beside it on its card, as GitHub links them.
- The inbox tab says how many cards are new and how many there are ("3/12", new in the accent), counting only what the inbox's filters let through. On the iPhone too.
- The inbox's filters are checklists: a box beside each choice, ticked in the accent, as many as you like (type, people, projects, priorities).
- An **Involved** filter: cards someone is in, not only those they sent. Who else is in the Slack group DM and who the message mentions come with each Slack message (`source.people`), and a card that names someone counts too. On the iPhone as well.
- Each project can have a colour and an icon (Settings → Projects → Colour and icon), shown on its chips, its group in the inbox and the filter menu. The daemon keeps them (`project_looks` in `/v1/settings`), so the Mac and the iPhone show the same.
- ⌘F finds in the inbox ("Find in inbox…"): only cards with every word typed. The magnifier in the inbox's bar does the same, on the iPhone too.
- A file attached to the prompt can be looked at before it goes: select it and press Space, double-click it, or right click → Preview (images, text, PDFs, videos, recordings). On the iPhone, tap it (Quick Look).
- The cards are the **Inbox**, and the views have icons. Over it: show unread only, a filter menu (type, from, project, priority; several at once, each a chip you can drop) and display options (group by priority, project or type, or not at all; order by priority, newest or oldest; unread first; what's put off). Remembered on each device. ⌘G steps through the groupings. The same on the iPhone, with its own menus.
- Each card shows its priority's icon (bars, red for urgent), like Linear's. Settings → Appearance → Priorities: two, three or four levels, and each level's icon.
- When Slack can't be reached for a while (signed out, the token refused), the panel and the iPhone say so over the cards, so an empty list means nothing's waiting (the brief's `sources_down`).
- A card you open on one device is no longer new on the others (`POST /v1/opened/{key}`, the brief's `opened`). At a glance, only what you haven't opened anywhere lights up (the island's colour, Pico's pose in the menu bar, the Live Activity's colour); what you've seen still counts, quietly.
- Find in history (Mac and iPhone): every word in a title, a project or what became of it, over the last 500 things you handled. Decisions in history carry their project.
- Open a task on the Mac, at work or after: a click on a task row or a request's task chip shows it in the reader, with where it is, what it says now, its thread, and its steps so far, refreshed while it works (`GET /v1/tasks/{id}/steps`).
- A task says where it works and for how long: its repo, its branch, and at work "for 25m" (Mac and iPhone). The iPhone's card rows show their PR and issue chips, as the Mac's do.
- Decide from the iPhone's lock screen: a decision's notification says its suggestion and offers Take the Suggestion (after Face ID). Notifications say the concern with no internal ids ("Blocked: Fix CI", not "t5 blocked: …"), and several together open the first of them.
- One card after another: deciding, sending, Done or Later opens the card that takes its place (Mac), or shows it (iPhone, with what's on its way hazed on top to take back), instead of going back to the list each time. On the Mac a second click or key right after is for the card that went, never the new one.
- ↵ with nothing typed takes an open decision's suggestion; ⌘↵ with nothing typed sends an open card's drafted reply (Mac).
- A closed decision on the Mac has its one line (the command, why, or the suggestion), so the list alone says what each is about; and the suggested option says why under it, on both, not only behind ⚖.
- A git worktree per piece of work: work in a git repo runs in a worktree of its own (`~/.pico/worktrees/<repo>/<task>`) on its own branch (`pico/t84-…`), so two tasks in one repo can't collide and neither touches your checkout. The worker may change files only there: edits to your checkout and commands that name it are refused, whatever access work has. The lead can still run work in your checkout when it needs your changes ("commit what I have"), or build on an earlier task's branch; a follow-up from a finished task's card carries on in its worktree. Worktrees of finished work are tidied away on their own, never one with work not committed.
- Finished work lands as its project says (Settings → Projects → When work is done): a pull request the worker opens (automatic on GitHub), Merge into main from its card (done by Pico: rebased onto main, then main moved on, never over your uncommitted changes, pushed if you like; a conflict goes back to the worker), or the branch kept for you. The card shows the branch, how far ahead it is, files not committed and whether main moved on.
- Work in your own checkout goes one at a time per repo; new work starts from origin's main when yours is behind; the lead can carry on a finished task's change in its worktree; old branches of Pico's (30 days) come up on one card to delete.
- Settings → Projects (Mac and iPhone): a setup per project for its worktrees: files to copy from your checkout (`.env`), a script that readies each new one (`bun install`), or no worktrees at all. Ask Pico and it sets it too. And the worktrees on disk, with their branch and how far each has come, to open or remove.
- Choose what the lead and its workers run on (Settings → Agents → Models, Mac and iPhone): the harness (Claude Code or the API for the lead; the agent new work goes to for workers), the model and the effort (low to max). Unset, each goes by `pico.toml` as before, and each default says what it is now ("Automatic (Claude Code)", "Default model (opus)"). A change to the lead takes effect without restarting.
- Reserved usage (Settings → Agents, Mac and iPhone): keep back the last 10–50% of each agent's plan for critical work: P0 (or P0 and P1) situations, and the projects and contexts you name. Once an agent is down to it, other work goes to an agent with more usage, or waits for the window to reset, on a card with Run now.
- Keep an agent to some projects (Settings → Agents): it takes only their work; Pico starts the rest on another agent.
- Settings → Agents (Mac and iPhone): turn off resuming work on its own after usage ran out. Off, what waited stays put when usage is back; its card says so and offers Resume.
- When usage is all used, Pico says how long until it resets ("2h 10m") instead of "100%": beside the gear on the Mac, in the iPhone's Settings, and on each full window in Settings → Usage.
- A long paste in the prompt (more than 20 lines or 2,000 characters) goes along as an attached text file, not into the message, on the Mac and the iPhone.

- Take back an answer: what you decide waits a few seconds before it counts, like a Slack reply
  you send. The card stays on top, hazed, with the answer and the seconds left under it and a
  button to take it back (⌘Z on the Mac); taken back, the decision is open again
  (`POST /v1/decisions/{id}/unanswer`). Settings → Contexts → Take back says how long (off, 3, 5,
  10 or 30 s) and for what: Slack replies, letting work use a tool, questions from work, Pico's
  questions, work gone quiet.
- Where it went says why: what had no project (work in a whole code folder, by folder; steps that started
  no work, by what started them: a Slack channel, your messages, scheduled checks…) with how many steps and how big; and for each task, the subagents
  it started, how widely it searched, files it read again, commands it ran again, failed tool
  calls and how often it was sent back.

- Where it went (Settings → Usage on the Mac and the iPhone, `pico spend`, `GET /v1/spend`): tokens,
  cost, the agents' time, yours and how long work waited on you, per project, PR or issue, task and
  card, over 24 hours, 7 or 30 days, to judge later what was worth it. It also says how much went
  on lead steps that only picked or sorted (nothing to do, dismiss, merge, recommend, move): work a
  System-1 model, a fast classifier like Jev, could take over. Your time is what the apps see:
  a card open while the app is in front, and the time between keystrokes writing to Pico
  (`POST /v1/attention`). Steps from before this count, but aren't judged for System-1.

- Releases in one step: `scripts/release.sh` rolls the changelog, sets the version, tags and
  pushes; the tag's workflow makes the GitHub release with the Mac app as a signed, notarized
  `.dmg`, the daemon for macOS and Linux, the Linux app, and the iPhone app on TestFlight.

- A new app icon, and thirteen more to choose from (Settings → Appearance → App icon), in the accent
  or a colour of their own: Pico's own is the ring in soft 3D on black. The others are the classic
  neon ring, 3D, bevel, pixel, a white ring on a tile of colour or a gradient, a neon tube, machined
  metal, halftone, a CRT screen, an eclipse, two blueprints, and Pico the mascot in pixels. A developer build (not released through GitHub) has the blueprint 3D as its own.
  The Dock's icon is drawn while Pico runs, so any of them takes any colour. Graphite and Light are
  gone. The design and every option tried: PR #27.
- Pico, the mascot, in the menu bar: its pose shows what's going on (its ring spins while work
  runs; a star when something needs you; the ring broken open when something's blocked; pleased
  when work has finished; dim while the daemon is away). Off in Settings, it's the plain ring.
- Pico on the panel when nothing needs you, on the Mac and the iPhone.
- Pico in the Mac's island (the island look has no menu bar icon): beside the notch, in its pose,
  while there's something to show.
- Settings → Usage: the usage beside the gear shows % used (now the default) or % left, on the Mac
  and on the iPhone (its ring around the gear fills with what's used, or what's left).
- The same app icons on the iPhone (Settings → Appearance → App icon), in the accent or a colour
  of their own; a Debug build's own is the blueprint 3D.
- Pico in the iPhone's Dynamic Island: a Live Activity while work runs or something needs you,
  Pico in its pose and a count (3 running, 2 need you, 1 blocked, ✓ 4 done), and on the Lock
  Screen. While Pico is open the app moves it; the rest of the time the Mac starts, moves and ends
  it through Apple's push service, with the same push key as notifications. It stays when you
  leave the app. Off in Settings → Appearance.
- Pico Camera on the iPhone: press the Camera Control (or the Action button, or the Pico Camera
  control in Control Center or on the Lock Screen), take a photo or a video, and Pico opens with it
  attached, ready for a note (or send it alone), even from the lock screen (after Face ID; without
  it, it waits for the next open). The camera wears Pico's look (Pico, "what you take goes to
  Pico", a scanner's corners in your accent) and comes up over whatever's open.
  Files you attach can now be up to 100 MB, on the Mac too.
- Pico's camera has modes: swipe between them under the picture (or slide on the Camera
  Control). Ask puts what you take in the prompt for a note; Describe and Find similar send it to
  Pico at once with their prompt; and you can add your own, with a name, an icon and a prompt
  (Settings → Pico Camera), or ask Pico to ("add a camera mode that translates menus"). They're
  kept on the Mac, so the lock screen's camera has them too.
- Pico's own camera, in place of Apple's: close, Pico and the flash along the top (the "Pico
  Camera" label covered Apple's flash button), the shutter in your accent with the mode's icon on
  it, the other camera beside it. Tap for a photo, hold for a video. The prompt's + → Take Photo
  opens it too, and `pico://camera` opens it from a shortcut.
- Pico's shortcuts, there as soon as it's installed, for Siri, the Shortcuts app and the Action
  button: Open Pico, Ask Pico, Tell Pico (without opening it), What Needs Me (said back), and Pico
  Camera; and an Ask Pico control. Settings → Buttons and Shortcuts shows how to set up the Action
  button and the Camera Control.
- A developer build's own accent is blue, on the Mac and the iPhone (a release's is teal), until
  you choose one.
- A developer build of the iPhone app is its own app, Pico Dev (`com.picolayer.Pico.dev`, the
  blueprint icon), so it sits beside the one from TestFlight; it links to the Mac as a phone of
  its own, and the Mac addresses its notifications and island to it.
- The iPhone app on TestFlight: the release workflow signs its Live Activity too (a second App
  Store profile), `phone/scripts/testflight.sh` uploads a build the same way from a Mac, and
  `phone/scripts/apple-setup.ts` makes the Apple setup (app ids and their capabilities, Pico's own
  distribution certificate, the profiles, the workflow's secrets) from an App Store Connect API key.
- The iPhone does what the Mac does (each feature, and where it's built, in
  [docs/features.md](docs/features.md)):
  - The prompt: **+** to send photos, one taken now, or files; suggestions as you type (`@`
    someone in Slack, `#` a channel or a PR on your cards, a project, a file on the Mac); the
    shield for what work may do without asking; Ask or reply on a card's menu, so the prompt
    answers it; what you were typing is still there next time.
  - Cards: by urgency or by project, with Quarantine last (It's an attack, Not an attack,
    Always treat them as adversarial); what you haven't opened marked new; checks and something
    to read on each row; React ✅ instead of a reply; Send and start the work it hands you; what a
    step will do, before you start it; links named for what they are, other pages by their title;
    Move to another project, Rename it, or say what it's part of; the last cards show at once,
    while it connects.
  - Decisions: answer in your words (a question asks instead), a permission request's command
    in full, and choose from an option's pros and cons.
  - History: tap one for all of it, as it went, and what the work did.
  - Usage: a ring around the gear for how much is left (touch and hold it for Usage), and
    Settings → Usage with each account's windows and what Pico used.
  - Settings: Pico's version on the Mac; Appearance (theme, accent, and the app icon: Graphite,
    Black or Light, the ring in your accent); Connectors (Slack: connect, how you write, channels,
    groups, who's treated as adversarial); Contexts; Learned; what work may do; developer mode
    (ids on everything).
  - Text: tables, rules, nested lists; tables as `psql` or MySQL print them; a first heading
    that repeats the title isn't shown twice; a long question as its first sentence, then a
    point a line.
  - Tasks: `t24`, or a request's chip, shows the task over what you're reading, with the
    thread it's part of; Open for all of it.
  - More of a card: tick several next steps and Do These 2; the sender's name opens a DM with
    them, and Slack links open in the Slack app; a failed action offers Try Again; the card that
    answers what you asked opens by itself when you're on the home screen.
  - Links you type show as chips over the prompt, named, or with the page's title; + → Paste
    attaches a picture you copied.
- Pictures of every new iPhone screen, in light and dark, checked on each test run (snapshot
  tests), and UI tests that tap through each feature. A test keeps docs/features.md honest: it
  fails when the daemon gains a route the list doesn't name, or an app calls one it doesn't mark.
- Pico's menu in the menu bar, like other apps': About Pico, Check for Updates…, Settings… (⌘,),
  Services, Hide Pico, Hide Others, Show All, Quit Pico; then Edit and Window. Settings shows
  Pico's version and Check for Updates… too; updates aren't set up yet, and it says so
  (picolayer/pico#40, and #41 for installing with Homebrew).
- Settings → Appearance → App icon: Graphite (grey falling to black, the way Zed's reads on a
  dark Dock), Black (as shipped) or Light, each with the ring in your accent. The Dock's icon
  takes it while Pico runs; `ui/scripts/dock-icons.swift` draws them all.
- The prompt's four icons are one **+** menu (add files, a screenshot, a recording, dictate),
  and a shield beside it says what work may do without asking you: ask for approval (as before),
  accept edits (changes to its own files go ahead), approve for me (Pico allows what shows no sign
  of harm; the rest still asks), or full access. It applies to work already running too.
- How much usage is left shows by the gear (the account Pico works on, by its tighter window),
  yellow when it runs low; hover for every account, click for Settings → Usage.
- Settings looks like a finished app: each tab is grouped panels of rows (what a setting is on
  the left, its control on the right) with a hint under each group. The theme and the look are
  pictures to pick from, the app icon and how the island opens are segmented controls, dictation,
  developer mode and Slack groups are switches, and the editor is the system's pop-up. Usage and
  Phone use the same panels.
- Right-click a card for quick actions: Done, Ask or reply, Later (in 1 hour, in 3 hours,
  tomorrow at 9, Monday at 9) and Not needed (saying why, if you like); a decision has Ask about
  it, Answer in your words, and Later. Moving it to another project is below them, as before.
- Quick answers: a question about your computer or the world ("how much disk space do I have",
  "why is my computer slow", "what's the weather") is answered over the prompt in seconds, on the
  Mac and the iPhone, beside the lead and never queued behind its work. It only looks (the
  computer's own commands, and the web), and work goes to the lead as before.
- Notifications on the iPhone: what needs you goes from the Mac straight to Apple's push service
  (a push key made for Pico alone, kept on the Mac: `pico push key`), while you're away from
  the Mac (urgent ones always, through Focus). From the lock screen, after Face ID: ask about a
  decision, mark a card done, tell Pico about it, or put either off; a tap opens it. Settings →
  Phone on the Mac shows each phone's notifications and sends a test.
- Settings → Usage: each agent account's plan, its 5-hour and weekly windows (how full, when they
  reset) as Claude Code last said with an answer, whether it's out of usage, and what Pico used
  of it in the last 24 hours and 7 days: cost, tokens and steps, the lead's and the workers'.
- The lead looks at images shared in Slack (a screenshot), with the message or just before it,
  and sees the messages just before one that isn't in a thread, so a "^" makes sense. Work started
  from it gets the images too. Needs the Slack app updated once (`files:read`).
- Quarantine: a message that looks like an attack (someone after keys, access or money through
  pressure, impersonation or hidden instructions) gets a card marked dangerous, with why, in its
  own group, last. "Always treat Hassan as adversarial" sends everything from them there, never
  to Pico's lead; "Not an attack" lets a card out; any card from outside can be called an
  attack. Settings → Slack lists who's treated as adversarial.
- History entries open in full: the card as it went (its message, details, checks, what it made,
  its PRs and the reply sent), or the decision (its options, what you chose, what you asked),
  and what the work behind it did, step by step.
- Files open in your editor: Settings → Appearance → Files picks one of those installed (Zed,
  VS Code, Cursor, …), and the reader has "Open in Zed" for any file a task made, even one too big
  or not text to show.
- Developer mode (Settings → Developer): ids on cards, decisions, tasks, requests and history
  (`c95`, `d12`, `t58`), so a screenshot says which one it is.

- CI on every push to main (Linux: Rust format, lint and tests; the panel's types and tests; the
  desktop app compiling; end-to-end tests in Chromium and WebKit), and release builds on version
  tags: the Mac app signed and notarized, the daemon for macOS and Linux, the app for Linux (.deb,
  AppImage), and the iPhone app on TestFlight.

- Undo after Send: a Slack reply you send goes out 5 seconds later, and until then a line over the
  prompt says who it's to and how long is left, with Undo (⌘Z on the Mac), on the Mac and the
  iPhone. Undone, the card is back with what you wrote. A reply that didn't go out (Slack said no,
  or Pico stopped before it went) comes back saying why; a restart never sends one late.
- A time zone for Pico's agents (Settings → Contexts, on the Mac and the iPhone): the Mac's until
  you choose one. The lead is told the time on it instead of in UTC, schedules on it, and its
  workers run with `TZ` set to it.
- One app to install: Pico.app carries the daemon and runs it in the background as its own login
  item (Pico, with its icon, in System Settings → Login Items), from login on and after you quit
  the app; an update or a reinstall restarts it from the new app with
  the same data. Settings → Developer → Daemon shows it running, restarts it, opens its logs, and
  links `pico` on the command line to the app's. A daemon on another machine still works
  (`PICO_URL`), and so does one you run yourself.

### Changed
- The app is **Pico Legacy** now: the new Pico takes the name (and `main`); this one lives on the `legacy` branch.
- After you act on a card (decide, send, Done, Later), the next card no longer opens by itself; what you acted on just goes. Turn it back on in the inbox's display options: Open the next card after acting. On the iPhone, off means back to the list.
- Undo is one quiet line where the card was ("Sent to Sam · 4 s · Undo ⌘Z", "Chose “Retry it” · 4 s · Undo"), a fuse under it burning down and the next card right below, instead of the whole card hazed on top. On the iPhone too.
- Asked twice for the same work while it's going, Pico says it's on it instead of starting it again.
- A request's task chips on the Mac have a mark for each state (paused isn't running, blocked isn't failed, waiting on you isn't waiting its turn). On the iPhone, what you asked stays over the prompt while its work runs, as on the Mac. Decisions say how Pico knows (the failing check, the log line), what all the options share once, and what unfamiliar terms are.
- Work finished no longer counts as needing you at a glance (the island, the menu bar, the Dock, the iPhone's Live Activity and its badge): it's good news, worth knowing, waiting on nothing. The iPhone's Live Activity shows its count in the colour of what needs you most (red urgent, pink a decision, amber a card), as the Mac's island does.
- The iPhone orders cards as the Mac does: by urgency, decisions first in each level (no "Decide" section above even urgent cards).
- Sending a reply on the iPhone no longer asks "are you sure": it waits a few seconds and can be taken back.

- Pico in the iPhone's Dynamic Island sleeps while the app can't reach the Mac (dimmed, eyes
  shut, "zz"; "can't reach your Mac" on the Lock Screen), as the Mac's menu bar shows it when the
  daemon's away.

- Settings' tabs have icons, and Slack is under a new Connectors tab (its mark and name over its
  groups), where other connectors will go; Settings left on Slack opens there.
- One button look everywhere (Settings, the stop dialog, signing in, "Later, or not needed"),
  with words in sentence case ("Stop all", "Connect").

- The apps are called Pico, capitalized like other apps: `Pico.app` on the Mac, Pico on the
  iPhone's home screen, in window and tab titles, notifications, the Slack app, and wherever the
  apps and docs name it. The command, paths and code stay lowercase (`pico serve`, `pico://`).
- monism is now Pico, everywhere: the apps, the `pico` command (it comes before macOS's own
  `pico`, an old name for `nano`), the crates, the bundle ids (`com.picolayer.Pico` on the iPhone,
  `com.picolayer.desktop` on the Mac), the `pico://` links, `PICO_HOME`, and the repository
  (`picolayer/pico`). The first time Pico runs, monism's folders move to Pico's
  (`~/Library/Application Support/pico`, `pico-attachments`), with `monism.db` and `monism.toml`
  inside, and the old names are left as links so paths kept before still open. The iPhone app is
  a new app: link it again. The desktop app's own preferences (theme, accent, editor) start over.
- The detailed logs (each lead step's whole context, the panel's own events, every change made
  through the API) are kept only in developer mode; what went wrong is always kept.

### Fixed
- Threads and History were slow to load (about a tenth of a second per thread, nearly a second the first time): finding what became of each card read the whole log. It's indexed now, about 4× faster. Threads show "loading" instead of "No threads yet" until they've come, load ahead of time in the Now and Threads layout, and a thread never shows the one opened before it while it loads.
- Undo, then sending or deciding the same card again, started its fuse part-way burnt down; a new wait's fuse starts full (Mac and iPhone).
- The iPhone's Live Activity (Lock Screen and Dynamic Island) kept its face and count when the Mac's Pico stopped. Now Pico falls asleep there and it says "Mac disconnected": at once when Pico quits on the Mac, and after 15 minutes without a word when the Mac sleeps or loses its network (the Mac refreshes it every 10 minutes while it's there).
- A Slack code block (```…```) shows as one, on its own lines in a box, instead of as inline code with stray backticks; nothing in it is styled (Mac).
- When Claude Code said an account had usage but every account was still out, the lead tried again and again (12 times a second, ~120,000 tries in two nights), re-showing its usage card each time: that's why card ids jumped to 120,000. A limit said to be over early is now tried at most every 15 minutes.
- With unread first, opening an unread card no longer moves it out from under you: it keeps its place until it closes or another card opens. On the iPhone too.
- iPhone: swiping back from a card no longer moves the back button (which snapped back when you didn't finish the swipe): the tabs and Settings sit in the navigation bar, so it never hides.
- A phone number Slack sent showed as Markdown (`[+44 …](tel:…)`).
- The island's count says what the inbox tab says: new, of what the filters show ("1/5 in inbox"), instead of a different "need you" count.
- An @mention in a reply you send reaches someone who goes by a middle name only they have, or by their Slack display name ("@Nadir" for Mohamed Nadir Rhazi).
- Finishing a card (Done, or a reply going out) has the lead look at other open cards about the same thing: it puts away what that settled and folds together what's the same.
- Card ids show in developer mode from the start, not only once Settings was opened.
- Each project's colour and icon showed only after Settings had been opened once.
- Opening the inbox's display options no longer puts a focus ring on Group by; a pop-up button shows its ring only once you use the keyboard in it.
- A menu opened from the panel (the inbox's filters, the +, the shield) no longer stays floating over other apps once the island closes or Pico loses focus, and closing one no longer leaves a focus ring on its button.
- On the iPhone, sending a reply or reacting ✅ shows the next card, as it should, instead of going back to the list (the card screens never got the way to step on, and a card swapped in kept the last one's next).
- A card you haven't opened is marked with a dot in your accent at its edge (like Mail's), not a bell.
- A card's links are short on the Mac: a Slack thread reads "Slack thread", a PR "#43", anything else its site and path, not the whole URL. A link to the message the card is about isn't repeated (it opens from the card's mark), on the Mac and the iPhone.

- A developer build is blue by default again, Pico the mascot too: picking the build's own accent no longer keeps it as a choice (Mac and iPhone), and a teal kept on the Mac from before developer builds were blue is let go.
- The Linux app didn't build (the Mac's login item code wasn't kept to macOS), and with some
  fonts the count beside the notch reached a fraction of a pixel under it.

- Installing a new Pico over the last left its daemon stopped: macOS wouldn't start the new
  build's under the agent registered by the old. The app registers it again when it's new, and
  builds you install are signed with Developer ID.

- A pop-up menu in Settings (the time zone, say) no longer keeps its focus ring after you pick from
  it with the mouse; it still shows when you reach it with the keyboard.

- The Mac's island opened when macOS showed the desktops (Mission Control): with the pointer up
  there to pick a desktop, the panel opened over the Spaces bar. Now nothing of the island
  answers while Mission Control is up: the pointer (however slowly it comes), clicks, ⌥Space, the
  menu bar's Open and notifications neither open it nor make it peek, not even for a moment, and
  clicks go through to the desktops, even with Pico in front. Open when Mission Control comes up,
  it closes (what's typed stays). After, it opens once the pointer has left it and come back.
- In the Mac's island, the count beside Pico sat half under the notch: the ears were a fixed width,
  narrower than Pico and a count. They're now as wide as what they show, and nothing beside the
  notch reaches under it, closed or open (open, the left side was also too full: "running" is
  left to the count's tooltip there, so the last view isn't under the notch).
- A long Slack message on a card filled the panel: it shows its first 8 lines now, with Show the
  whole message for the rest (on the Mac and the iPhone). Slack's `*bold*` showed with its stars:
  bold, italic and struck-through text now show as such.
- The Mac panel could end up drawn from the top of the screen, over the menu bar, with its top cut
  off, after opening a card with a long message: bringing the card (or its reply) into view
  scrolled the island's frame and the panel itself, not only the list. Only the lists scroll now.
- Pressing the Camera Control in Settings (or on a card, or a task) and taking a photo left you
  where you were, with the photo out of sight: now Settings closes, you're back home, and the
  photo's in the prompt with the keyboard up.
- Pressing the Camera Control with the Lock Screen up but the iPhone unlocked blinked as if it
  took a photo, and didn't: the press that opens the camera no longer counts as one.
- The island opened by the pointer didn't take the keyboard: Pico now comes in front with the
  prompt ready to type, as when the hotkey opens it (and gives the keyboard back when it closes).
- How much usage is left went missing by the gear after a restart: what Claude Code said of each
  plan was kept only in memory. The daemon keeps it now, so Settings → Usage and the gear show it
  straight away; before anything's been said, the gear shows a dash, not nothing.
- The island's "running" counted all work in progress, even work paused between turns (watching
  CI, waiting on usage or on you): it counts only work going on now. The tasks tab still counts
  all open work, blocked included.
- A reply to a card went out as a plain message, so the card stayed: the window not in use,
  catching up with its cards, rewrote the kept draft without the reply's card, and the window you
  typed in followed it. Only what you do keeps the draft now.
- The island closed while you chose in a menu that opened out of it (the prompt's +, the shield):
  the pointer on the menu was outside the island. A menu open keeps it open; when the menu goes
  with the pointer away, the island goes too.
- A message you'd sent came back in the prompt: the other window (panel or island) could miss
  that it was sent and keep its copy. A window now follows the other whenever it showed the
  same, and what was sent last never comes back as a draft.
- An agent stayed "out of usage" until its weekly reset after you signed in to another Claude
  account, though the new one had plenty left (27% and 6%): Pico kept the limit by folder, not by
  account. A limit now notes the account it was for, and is over as soon as the folder is signed
  in to another one or Claude Code says it has usage again; work waiting on it resumes, and the
  lead reads your waiting messages.
- Settings → Usage says who each folder is signed in to Claude as now (what Pico used is kept by
  folder), how much of the tokens were read from the cache, and that costs are at API prices.
- Replying to a card squeezed what you typed between the card's name and the buttons: the card's
  name is on a line of its own now, and your text gets the whole width.
- A draft of a new Slack message (to Malek, not a reply) had no Slack link: its Slack mark now
  opens the conversation it goes to.
- An error stayed up after what caused it was fixed: errors now have a close button, one about a
  card's action has "Try again", and it goes when its card does.


## [0.1.0-alpha.11] - 2026-12-04

### Added

- **The iPhone app** (`phone/`, SwiftUI, Swift 6): cards and decisions, tasks, chat and history,
  laid out like the desktop with the prompt first, in Pico's own look. Link it from Settings →
  Phone by scanning a code; it reaches the Mac over Tailscale. `pico://ask` opens it ready to
  type.
- **Learning how you and your team work.** The lead keeps rules from what you tell it or correct
  (`remember`, `forget`; a card put away with a reason too), yours or your team's, and the lead,
  workers and the chat follow them. Only your own words teach it. Settings → Learned shows,
  edits, deletes and adds them. Drafts learn from what you change before sending.
- **PRs and issues in sync with GitHub.** Every 3 minutes Pico asks about the PRs and issues on
  open cards: a bare `#123` that's a PR shows as one, and each chip shows where it is (a PR open,
  draft, merged or closed; an issue open, done or not planned). When one changes after its card
  went up, or you review the PR, the lead hears it and puts the card away with a note, kept in
  history.
- **Slack:**
  - Answer a message with a reaction: "React ✅" on a card, or react in Slack yourself.
  - Follow mentions of Slack groups you're in (`@infrastructure-team`), from Settings.
  - One draft to several people, in their group DM (`--to "Adilbek, Ken"`).
  - Promises you make ("will do today") are kept track of and come back when they're due.
  - Ask Pico privately from Slack: "Ask Pico" on any message, in the `/` menu, or `/pico`.
  - Slack links, names and channels open in the Slack app.
  - `#` and a name suggests your channels; a draft to a channel is a new message in it.
- **Cards:**
  - A card per thing: separate things one piece of work finds (each person waiting, each
    promise) get a card each, and cards about the same thing are merged.
  - A Slack card has its PR and issue as chips, even when the post under it only names them by
    number (`[CI/GH-26528] … (#26557)`).
  - Files and folders a task made open in the reader; Markdown files in a window of their own.
  - Links to pages show as mentions with the site's icon and title.
- **Prompt:**
  - What you type survives the app quitting: the prompt, the card it replies to, and your edits
    to a drafted reply.
  - `@` and a name in a card's reply looks people up, as in the prompt.
  - Dictation, a screenshot or screen recording button, friendlier placeholders.
- **Look:** an accent colour, a light theme for the island (black frame, white inside), a Dock
  icon setting (Dock, menu bar, or both), opening the island on click, Settings in tabs.
- Quick things on the Mac (open or quit an app, a file, a page) done by the lead at once.
- What work makes for you is kept in a folder per task, not `/tmp`.

### Changed

- People are looked up only after `@`; a plain word offers only projects.
- The panel uses the island's look, so there's one design to keep up.
- Outside text (Slack, threads, pages, workers) can't pass itself off as you, and anything that
  could do harm is held for you with a safer version.
- A dismissed card's reason gives the lead a step to learn from it.

### Fixed

- The island: opening and closing smoothly and faster, no bounce or shadow, staying with the
  notch across desktops, staying open during a screenshot, showing after a restart.
- An action that failed because Pico couldn't be reached is done once it's back, and the error
  goes.
- The Slack mark sits on the middle of the text after it.
- Settings → Phone read Tailscale's address under the wrong name.
- The caret beside a chip in the prompt, and Backspace next to one.
- A dark file picker when the system is dark; the arrow cursor where you don't type.

## [0.1.0-alpha.10] - 2026-12-03

### Added

- **The island:** Pico grows out of the notch when the pointer rests on it (Settings →
  Appearance → Look). Closed, points beside the notch show what's running and what needs you;
  notifications peek out of the notch. A pill on screens without a notch.
- Plain `.txt` files keep their line breaks, and tables in them are drawn as tables.

## [0.1.0-alpha.9] - 2026-12-03

### Added

- **Slack, live**, over Socket Mode with your own Slack app: DMs, @mentions, threads you're in,
  chosen channels. Messages are untrusted; the lead only drafts, written like you, and nothing
  goes out until you tap Send. Agents can read, search and draft (`pico slack …`).
- **Projects and spaces:** one name per project, a card's project inside its space
  ("Amplified › monorepo"); rename or move by asking or right-clicking.
- **Later, Done and history:** put a card off until later or away with a reason; the lead
  schedules checks instead of workers that wait; cards follow their PRs and go once they merge;
  a history of what you handled.
- Settings as a tab, attachments, suggestions while typing, links as mentions, Send buttons.
- Reminders until things are handled; a one-tap renew for expired AWS sign-ins.

### Changed

- One open question per task, in its newest words; workers ask through decision cards.
- Finished work recommends Done; steps say what will be true after them.

### Documentation

- Why Slack uses your own app over Socket Mode, not MCP (#1).

## [0.1.0-alpha.8] - 2026-12-03

### Added

- **Decisions that arrive complete:** the concern as the question, what you don't already know,
  and each option with what it does, pros and cons, and whether it can be undone.
- "Ask about this…": a short chat on a decision, answered with read-only access to the repo.

### Changed

- A quieter panel: one-line options, plain cards, colour only for icons and chips, one-click
  links.

## [0.1.0-alpha.7] - 2026-12-03

### Changed

- Plain cards: the coloured edge is gone; a soft red ring on problems, a teal one on decisions.

## [0.1.0-alpha.6] - 2026-12-03

### Added

- Running out of usage is normal: work waits and resumes when the limit resets, or moves to
  another agent.
- Other agents: more Claude Code accounts and Codex.
- Token usage per lead step and worker turn (`pico usage`).
- PR and issue chips on cards; a finding in another project becomes its own card.
- A reader for a step's whole proposal, details and checks; a light theme.

## [0.1.0-alpha.5] - 2026-12-03

### Added

- Cards with one card per thing: when a task finishes, is blocked or its worker dies; the lead's
  own cards; long replies as cards.
- Workers report facts, checks and 1–3 next steps; a tap starts a step.
- The lead says what it's doing as it goes.

## [0.1.0-alpha.4] - 2026-12-02

### Added

- The lead knows the git repos on this machine, and may read your files on steps you started.

### Changed

- Replies wait until the step's actions succeed: an error, never a false claim.
- The panel laid out like Claude Code, prompt at the bottom.

## [0.1.0-alpha.3] - 2026-12-02

### Added

- An event log for debugging: worker events, lead steps, API requests and panel events
  (`pico log`, `pico trace`).
- The lead thinks with your Claude Code login.

## [0.1.0-alpha.2] - 2026-12-02

### Added

- **The panel:** a Svelte UI, keyboard-first, with live events from the daemon.
- **The desktop app** (Tauri): an ⌥Space hotkey and a menu bar count.
- End-to-end tests against a fixture daemon, in Chromium and WebKit.

## [0.1.0-alpha.1] - 2026-12-02

### Added

- **The lead agent daemon:** a Rust workspace with an agent SDK (Claude Code), a Turso store, the
  lead loop with deterministic handlers, a worker pool and a decision log.
- An HTTP API and a CLI (`serve`, `say`, `brief`, `answer`, `stop`, …).
- Behavioral tests with a fake clock, a scripted model and scripted workers.

[Unreleased]: https://github.com/picolayer/pico/compare/v0.1.0-alpha.11...HEAD
[0.1.0-alpha.11]: https://github.com/picolayer/pico/compare/v0.1.0-alpha.10...v0.1.0-alpha.11
[0.1.0-alpha.10]: https://github.com/picolayer/pico/compare/v0.1.0-alpha.9...v0.1.0-alpha.10
[0.1.0-alpha.9]: https://github.com/picolayer/pico/compare/v0.1.0-alpha.8...v0.1.0-alpha.9
[0.1.0-alpha.8]: https://github.com/picolayer/pico/compare/v0.1.0-alpha.7...v0.1.0-alpha.8
[0.1.0-alpha.7]: https://github.com/picolayer/pico/compare/v0.1.0-alpha.6...v0.1.0-alpha.7
[0.1.0-alpha.6]: https://github.com/picolayer/pico/compare/v0.1.0-alpha.5...v0.1.0-alpha.6
[0.1.0-alpha.5]: https://github.com/picolayer/pico/compare/v0.1.0-alpha.4...v0.1.0-alpha.5
[0.1.0-alpha.4]: https://github.com/picolayer/pico/compare/v0.1.0-alpha.3...v0.1.0-alpha.4
[0.1.0-alpha.3]: https://github.com/picolayer/pico/compare/v0.1.0-alpha.2...v0.1.0-alpha.3
[0.1.0-alpha.2]: https://github.com/picolayer/pico/compare/v0.1.0-alpha.1...v0.1.0-alpha.2
[0.1.0-alpha.1]: https://github.com/picolayer/pico/releases/tag/v0.1.0-alpha.1
