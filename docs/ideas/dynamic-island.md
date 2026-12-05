# Ideas: pico in the iPhone's Dynamic Island

What pico could show and do in the Dynamic Island (Live Activities) on the iPhone. These are
ideas only: none of it is built. The phone app has no widget extension, ActivityKit or App
Intents yet, and the Mac sends only `alert` pushes. `design.md` (Phone → Next) and
`requests.md` (Notifications and TestFlight) already list "Live Activities for running work"
and "answering a decision's options from the lock screen". This page covers those and more.

**Now** means pico already has what the idea needs: the data is in the brief and the actions
are API calls the phone makes today. It still needs the phone work and the shared plumbing
below. **Later** means pico needs a new capability first, and each one says which.

★ marks the five to build first ([Top 5](#top-5-to-build-first)).

## At a glance

| # | Idea | Theme | When |
|---|---|---|---|
| 1 | ★ The pico island: running on the left, needs you on the right | Running work | Now |
| 2 | ★ Follow what you just asked | Running work | Now |
| 3 | Done while you were away | Running work | Now |
| 4 | Out of usage: back in 47 min | Running work | Now |
| 5 | ★ Decide from the island | Decisions | Now |
| 6 | Allow or deny | Decisions | Now |
| 7 | Take the next step | Decisions | Now |
| 8 | ★ Send the reply (or react ✅) | Drafts | Now |
| 9 | ★ Urgent: the red island | Alerts | Now |
| 10 | Stop everything | Alerts | Now |
| 11 | A promise coming due | Promises and reminders | Now |
| 12 | Back at 9:00 | Promises and reminders | Now |
| 13 | To-dos with a time | Promises and reminders | Once PR #7 merges |
| 14 | Ask pico by voice | Voice | Now (phone only) |
| 15 | Ask about a decision by voice | Voice | Now (phone only) |
| 16 | Answer with Siri, in the car or on the Watch | Voice | Now (phone only) |
| 17 | Stop just this one | Running work | Later |
| 18 | Allow for the rest of this task | Decisions | Later |
| 19 | Watch a PR to green, then merge | Running work | Later |
| 20 | Acknowledge the incident | Alerts | Later |
| 21 | An agent is using your Mac | Alerts | Later |
| 22 | After your meeting | Promises and reminders | Later |
| 23 | On the way | Promises and reminders | Later |
| 24 | Talk it through | Voice | Later |
| 25 | pico on the side button | Voice | Later |
| 26 | Sessions in Orca, T3 Code and Rex | Running work | Later |
| 27 | One incident, the whole team | Alerts | Later |

## Rules every idea follows

These come from how pico already works (`design.md`, `ui.md`), applied to the island.

- **One island, not one per task.** pico is one lead you talk to, so it has one Live Activity.
  Each idea below is a state of it. The system shows at most one or two Live Activities in the
  island across all apps, so twelve of pico's would only push each other out. When several things
  compete, the most urgent one is shown: urgent, then a decision, then a reply waiting, then a
  promise due, then what you just asked, then running work.
- **It looks like the Mac's island.** Black, colour only as neon points: teal for running, amber
  for cards, pink for decisions, red for urgent, each with its count. Same words as the panel, no
  internals ("Resolve the incidents", not "worker t24 is blocked").
- **Only while you're away from the Mac.** It starts when the Mac has had no input for two
  minutes (the rule P1 notifications already use, `push.rs`) and something is running or waiting.
  It ends when you're back. macOS 26 also shows the iPhone's Live Activities in the Mac's menu bar,
  and a second island beside pico's own would be noise.
- **It replaces notifications; it doesn't add to them.** While the island is up, a new P1 item
  updates the island with an alert (it lights up and expands for a moment) instead of also sending
  a notification. P0 still gets its time-sensitive notification too, because that one gets through
  Focus.
- **Acting needs Face ID**, as the lock screen's notification buttons do. Every button is an App
  Intent with `authenticationPolicy = .requiresAuthentication`. Nobody answers for you from a
  phone left on a table.
- **Nothing goes out as you without a deliberate tap.** Send asks for a second tap (below), as
  the app asks you to confirm today.
- **Honest when the Mac can't be reached.** Each update moves the island's stale date forward
  (`staleDate`, 15 minutes). If updates stop (the Mac asleep, Tailscale off), the island greys
  out and says "Mac unreachable since 14:02". It never shows old counts as if they were live.
- **What a button does reaches the Mac now, or waits safely.** Buttons run in the app's process
  (`LiveActivityIntent`) and call the same API over Tailscale. If the Mac doesn't answer, the
  action goes into the outbox planned in issue #9 and the island says "Saved. It goes when your Mac
  answers." It is never dropped.

## What every idea needs first

**On the phone**
- A widget extension target in `phone/project.yml` with `NSSupportsLiveActivities = YES`, and one
  `ActivityAttributes` type shared with the app. Static: the Mac's name. Content state: the counts,
  the top item (kind, id, title, one line, up to three options, which one the lead recommends),
  what the lead is doing (`LeadActivity`), the dates that timers count from, and an urgent flag.
- App Intents in the app target (`LiveActivityIntent`), each a call `AppModel` already makes:
  answer, later, done, step, send, react, stop all.
- Deep links on tap (`widgetURL`) to the item. The notification code's `Route` already opens
  `d12` and `c156`.

**On the Mac**
- Tokens: the phone sends its push-to-start token, and each activity's update token, alongside
  the device token it already sends (`POST /v1/devices/{id}/push`).
- `push.rs` sends a second kind of push: `apns-push-type: liveactivity`, topic
  `com.picolayer.Pico.push-type.liveactivity`. It uses the same provider token, signed with the
  same ES256 key. pico's key is topic-specific, so test that it signs the `.push-type.liveactivity`
  topic before building on it.
- The content state is built from the brief by code (no model). The Mac compares it with what it
  last sent and pushes only when what's shown changes. Each push goes in the log (`push`) like
  the rest.

## Running work

### 1. ★ The pico island · Now

The brief at a glance, shaped like the Mac's island.

- **Compact.** Leading: a teal point and how many are running (`● 3`). It can't breathe as on the Mac: a Live
  Activity animates only when its content changes. Trailing: what
  needs you, with the colour of the most urgent kind (`2 ●`, pink if a decision is among them).
  A red triangle replaces it when something is urgent.
- **Minimal.** One point in the colour of the most urgent thing, with its count.
- **Expanded.** On top, what the lead is doing now ("Reading the Slack thread"). Under it, the top
  item that needs you: its title, one line, and its buttons (ideas 5, 6, 8). At the bottom: done
  since you left (with ✓ when it has proof), blocked, and the next thing due.
- **Lock Screen.** The same, with up to three needs-you items.
- **Interaction.** Tap: the app, on the top item. Touch and hold: expanded. Buttons: those of the
  top item.
- **Why.** You see whether pico is busy, stuck or waiting on you without opening the app or
  reading a stack of notifications.
- **Apple.** Starts by push-to-start when you leave the Mac (iOS 17.2+; a start push includes an
  alert, so it starts only when something is running or waiting). Counts and progress go at
  priority 5, which doesn't count against the push budget. A new needs-you item goes at priority
  10 with an alert. A Live Activity lasts 8 hours at most, so after a long day away it isn't
  restarted until something new needs you.

```
Compact          ( ● 3 ▄▄▄▄▄▄▄▄▄▄▄ 2 ● )

Expanded   ┌─────────────────────────────────────────────┐
           │ ● 3 running                   needs you 2 ● │
           │ Reading the Slack thread                    │
           │ Retry the flaky test, or skip it?           │
           │ ingest · Fix flaky test                     │
           │  [ Retry ★ ]   [ Skip ]   [ Ask… ]          │
           │ 4 done ✓ · 1 blocked · Ken due 17:00        │
           └─────────────────────────────────────────────┘
```

### 2. ★ Follow what you just asked · Now

You send something from the phone and put it away. The island follows that one request until
it's settled.

- **Compact.** Teal point and a short title ("Fix flaky test"), with the time since you asked (a
  live timer).
- **Expanded.** What you asked. Then what the lead is doing (thinking, handing off, reading),
  then the work's own one-line status from its latest report. When it ends: done with its proof
  ("PR #43 · tests 20/20 ✓"), or what it needs from you, with that item's buttons.
- **Interaction.** Tap: the request in the app. When it's done: buttons for its first next steps
  ("Open PR"), and Done.
- **Why.** This is the "Live Activities for running work" item already planned. The island turns
  "I'll check later" into seeing it finish.
- **Apple.** Started from the app as you send (the app is in front, so no push-to-start). The
  timer is `Text(timerInterval:)`, drawn by the phone with no pushes. The result stays on the
  Lock Screen for 15 minutes (`dismissalPolicy: .after`), then goes.

### 3. Done while you were away · Now

- **Lock Screen and expanded.** "While you were out: 4 done, 1 blocked". The done items each carry
  their proof (PR, tests); the blocked one says what blocks it and who can fix it.
- **Compact.** `✓ 4` in teal once nothing needs you.
- **Interaction.** Tap: History. Done clears it.
- **Why.** "Done" needs proof in pico. This is that proof, waiting where you'll look first.

### 4. Out of usage: back in 47 min · Now

When an agent account runs out (`UsageLimit`, with when it resets).

- **Compact.** A pause mark and a countdown to the reset (`⏸ 47:12`).
- **Expanded.** Which account is out, what's waiting on it ("3 tasks paused"), and that they go on
  at the reset.
- **Why.** It explains why nothing moves, so you don't open the app to find out.
- **Apple.** The countdown is drawn on the phone (`Text(timerInterval:)`): one push at the start,
  one at the end.

## Decisions needing you

### 5. ★ Decide from the island · Now

Decisions are what pico is for, and this is the item already planned as "answering a decision's
options from the lock screen".

- **Compact.** Pink point, `1 decision`.
- **Expanded.** The question (the concern, one line), the project chip, then a button per option
  (two or three), the lead's pick marked ★. Ask… and Later.
- **Lock Screen.** The same, with one line of context under the question.
- **Interaction.** An option: Face ID, then `POST /v1/decisions/{id}/answer`. The island shows
  "Answered: Retry ✓" for a moment, then the next thing. Ask… opens the decision's ask field in
  the app. Later: 1 hour, as on the notification.
- **Why.** One tap from the Lock Screen unblocks work, which is what pico most wants from you.
- **Apple.** Buttons work in the expanded and Lock Screen views only (iOS 17+). The compact view
  can only open the app. Pros and cons don't fit the 4 KB limit, so the island carries the labels
  only, and ± stays in the app.

### 6. Allow or deny · Now

Permission requests from work already arrive as decisions (`kind.type`, `tool`). In the island:
"Fix flaky test wants to run `cargo publish`", with Allow and Deny.

- **Why.** This is the Mac's planned "approval island", on the phone.

### 7. Take the next step · Now

A card's next steps ("Read and draft reply", "Recheck after promotion") as buttons in the
expanded view, at most two. `POST /v1/cards/{id}/act` runs the step. Steps that the risk check
holds (`risk.rs`) still go to the lead first, as they do from the app.

## Drafts to send

### 8. ★ Send the reply (or react ✅) · Now

- **Compact.** Amber point and who's waiting: "Ken · 1d".
- **Expanded.** "Ken · DM", what Ken said (one line), the start of the draft (two lines). Buttons:
  Send, React ✅, Later. Edit opens the reply in the app.
- **Interaction.** Send changes to "Tap again to send" for four seconds. The second tap, after
  Face ID, sends. The intent first fetches the draft from the Mac and sends the Mac's whole text,
  never the clipped copy in the island. React ✅ reacts on their message and puts the card away,
  as it does in the app.
- **Why.** Someone is waiting. When the draft is right, the island closes that loop in two taps.
- **Apple.** A Live Activity can't hold a text field, so editing is always in the app.

## Alerts and P0

### 9. ★ Urgent: the red island · Now

For P0: what the lead raised as urgent on a card (a production fire or a security problem posted
in Slack, an incident in `#incidents`).

- **Compact.** Red triangle, a short title and the time since it started ("Prod down · 12:04",
  counting up).
- **Expanded.** What's wrong and where it came from, what pico is doing about it, and the card's
  steps ("Investigate"). Later 15 min.
- **Lock Screen.** Red, at the top.
- **Interaction.** It comes in with an alert. While it's open, the P0 reminders
  (`remind_p0_minutes`) update the island instead of piling up notifications.
- **Why.** P0 is "push now". The island keeps it in view until it's handled, which repeated
  banners don't.
- **Apple.** Its relevance score goes to the top, so it's the one shown. The time-sensitive
  notification still goes too, for Focus.

### 10. Stop everything · Now

In the expanded view whenever work is running: Stop all, the ⌘. of the phone
(`POST /v1/stop`). It needs Face ID and a second tap.

- **Why.** If something looks wrong while you're away, the off switch is one gesture from the
  Lock Screen.

## Promises and reminders

### 11. A promise coming due · Now

The demo's promise reminder (`demo.md`), seen before it's late, not only after.

- **In the island.** The bottom line of idea 1 ("Ken due 17:00", counting down). When due,
  it becomes the top item: "Promised Ken: a reply in your DM", what you said, and how long Ken has
  waited.
- **Buttons.** Read and draft reply (the card's step), Done (already handled), Tomorrow.
- **Why.** The promise is in view in the hours before it's due. It needs no activity of its own,
  so it adds nothing to the push budget.

### 12. Back at 9:00 · Now

What you put off (`Later`) shows as the next thing due, with a countdown. Bring back now is a
button.

### 13. To-dos with a time · Once PR #7 merges

Notes and to-dos (issue #6, in review as PR #7) give to-dos reminders. When one is due: "Get
groceries · 18:00", with Done, In 1 hour and Tomorrow, as the reminder's card has in that PR.

## Voice

### 14. Ask pico by voice · Now (phone only)

Press the Action button (or Ask pico in Control Center), speak, and let go. The island shows a
waveform and "Listening", then your words, then the lead's ack and what it's doing, then its
answer as a line.

- **Why.** You can ask without unlocking or typing, walking or driving. This is the open request
  "Ask from anywhere on the phone: an App Shortcut for the Action button and Control Center".
- **Apple.** An `AudioRecordingIntent` must keep a Live Activity up while it records, so the
  island is part of how this works, not decoration. Speech becomes text on the phone
  (`SpeechAnalyzer`, iOS 26), and the text goes as a normal message (`POST /v1/messages`).

### 15. Ask about a decision by voice · Now (phone only)

Ask… on a decision in the island starts the same recording: "what happens to the retry queue if I
skip?" The answer (`POST /v1/decisions/{id}/ask`) comes back into the expanded view, under the
options, so you can decide right there.

### 16. Answer with Siri, in the car or on the Watch · Now (phone only)

Live Activities show in CarPlay and in the Watch's Smart Stack on their own, but their buttons
don't work in CarPlay. App Shortcuts with decisions as entities ("Tell pico: retry") let Siri
answer the decision the island is showing.

## Later: needs a new capability

### 17. Stop just this one

Stop on idea 2's request, not everything. **Needs:** a stop for one task (the API has only
`/v1/stop`, which stops all). A small change.

### 18. Allow for the rest of this task

Allow once, or Allow for this task, on idea 6. **Needs:** scoped worker permissions (issue #4, PR #5),
and a decision on how to offer scopes. The panel hides "remember for" for now (`design.md`, Open
questions).

### 19. Watch a PR to green, then merge

"Tell me when #43 is green." The island shows checks passing (`7/9 ✓`), then "Ready to merge",
with Merge. **Needs:** check runs read every minute or so (the PR sync reads only state, every 3
minutes), and a merge action that goes through the risk check.

### 20. Acknowledge the incident

Idea 9 with Acknowledge (it stops the paging), who's on call, and the incident's timeline line.
**Needs:** the Better Stack input (build step 6), and the lead allowed to acknowledge on your tap.

### 21. An agent is using your Mac

When work has control of the Mac's screen or browser (Reaching into apps, later), the phone gets
the same red state the Mac's island shows: "Agent using your screen · Check the billing page",
with Stop. **Needs:** that capability first. Then the phone becomes the off switch when you're not
at the Mac.

### 22. After your meeting

In a meeting, the island holds what isn't urgent, then shows "3 waiting, 10 min free". **Needs:**
your calendar: the Calendar access planned in Onboarding, or the on-device agent (issue #2) reading it
on the phone.

### 23. On the way

Leaving the office starts the island with what's waiting ("2 decisions for the train"), and
arriving at home holds the rest until morning. **Needs:** the on-device agent's location
capability (issue #2), kept on the phone.

### 24. Talk it through

A back-and-forth by voice: the lead's replies spoken (`AVSpeechSynthesizer`), the island showing
whose turn it is, and a decision taken in conversation. **Needs:** replies that come back fast
enough to talk to (streamed, short), and a spoken style for the lead.

### 25. pico on the side button

Hold the side button and talk to pico instead of Siri. **Needs:** Apple's assistant intent
(`assistant.activate`), which only some regions offer, and idea 14 working well first.

### 26. Sessions in Orca, T3 Code and Rex

Work running in those tools counts in the island and raises its decisions there too. **Needs:**
build step 10 (Working alongside Orca, T3 Code and Rex).

### 27. One incident, the whole team

The teammates on an incident share one red island, updated once for everyone. **Needs:** Apple's
broadcast channels (iOS 18), which have to be sent from a server. That's the push relay `design.md`
lists as next for other people's Macs, plus a notion of a team.

## Not worth building

- **A Live Activity per task.** The system shows one or two at a time. The rest would hide on the
  Lock Screen and use up the budget.
- **The transcript or the lead's every step in the island.** pico never makes you read
  transcripts. The island shows only the one line that changes.
- **Every P2 card.** P2 and P3 are brief-only by design. They show in the island as a count at
  most.
- **Chat in the island.** Typing needs the app. Voice (14) is the island's way in.

## Top 5 to build first

1. **The pico island (1).** This is the plumbing every other idea uses: tokens, the `liveactivity`
   push, the content state built from the brief, the stale state. It's useful as soon as it shows
   counts.
2. **Decide from the island (5), with Allow or deny (6).** Decisions are pico's core, the
   lock-screen answer is already on the Next list, and the decision API needs no change.
3. **Follow what you just asked (2).** It's the planned "Live Activities for running work", and
   it's the easiest to get right: started from the app, with a timer drawn on the phone.
4. **Send the reply (8).** It closes loops with people in two taps. That's pico's other half, and
   something T3 Code's progress-only Live Activity doesn't do.
5. **The red island (9).** It keeps a P0 in view until it's handled, and it turns repeated P0
   reminders into one place that updates.

Promise reminders (11) come nearly free with 1, as its bottom line. Voice (14) is the strongest
next step after these five.

## Apple constraints to plan for

- **Presentations.** Every Live Activity must provide the compact view (a leading and a trailing
  part), minimal, expanded (leading, trailing, center, bottom) and the Lock Screen. Tapping compact
  or minimal opens the app. Touching and holding shows the expanded view, which also appears
  briefly for an alert update. With another app's Live Activity running, pico's may be shown
  minimal, as a single point. On iPhone 18 Pro, both can show compact at a reduced width.
- **Buttons.** Buttons and toggles work only in the expanded and Lock Screen views (iOS 17+; pico
  targets iOS 26). They run App Intents. A `LiveActivityIntent` runs in the app's process, so it
  can reach the Mac and can start or update the activity from the background. Set
  `authenticationPolicy` to `.requiresAuthentication` for Face ID. There are no text fields, and
  buttons don't work in CarPlay.
- **No network in the extension.** A Live Activity runs in its own sandbox and can't fetch
  anything. Content comes only from the app (ActivityKit) or from pushes.
- **Size.** Static and dynamic data together can't be more than 4 KB, so the island carries short
  text, never drafts or pros and cons in full. Images must be no bigger than the presentation.
- **Duration.** A Live Activity is active for 8 hours at most, then stays on the Lock Screen for up
  to 4 more (12 hours in all).
- **Starting.** In general the app must be in front to start one. A `LiveActivityIntent` (Action
  button, Control Center) or a push-to-start push (iOS 17.2+, with the token from
  `pushToStartTokenUpdates`) can start one from outside. A broadcast push can't start one. The
  system caps how many can run at once (scheduled ones count too), so starting can fail and must be
  handled.
- **Update budget.** Priority 10 pushes count against an hourly budget and are throttled past it.
  Priority 5 pushes don't count but may arrive late. Use 5 for counts and progress, and 10 only for
  what needs you now. `NSSupportsLiveActivitiesFrequentUpdates` raises the budget, but pico doesn't
  need it, and people can turn it off in Settings.
- **Timers are free.** `Text(timerInterval:)` and `ProgressView(timerInterval:)` count on the phone
  with no pushes. Use them for elapsed time, countdowns and due times.
- **Stale.** `staleDate` sets `isStale` when updates stop. That's how "Mac unreachable" shows.
- **Which one shows.** If pico ever runs more than one, the highest `relevanceScore` gets the
  island.
- **People can turn it off** (Settings → pico → Live Activities). `areActivitiesEnabled` and its
  updates tell the app, and the Mac should then stop sending.
- **Elsewhere.** The same Live Activity shows in the Watch's Smart Stack (compact, or a custom
  `.small` layout), in CarPlay (compact, no buttons), in StandBy (the Lock Screen view, full
  screen) and in a paired Mac's menu bar (macOS 26, interactive).
- **Recording.** An `AudioRecordingIntent` must keep a Live Activity up while it records, or the
  recording stops (idea 14).
- **The push key.** ActivityKit pushes need token-based auth, which pico already uses. Other
  people's Macs need the push relay `design.md` plans for, as notifications do.

## Prior art

T3 Code has a "Live Activity Updates" setting for agent progress. Finished results stay visible
for up to 15 minutes, and background updates go through its T3 Connect relay, not a direct or
Tailscale connection
([docs](https://github.com/pingdotgg/t3code/blob/main/docs/user/mobile-notifications.md)). pico
would send straight from the Mac, and put decisions and drafts in the island, not only progress.

Sources: Apple's ActivityKit docs ([Displaying live data with Live
Activities](https://developer.apple.com/documentation/activitykit/displaying-live-data-with-live-activities),
[Starting and updating Live Activities with ActivityKit push
notifications](https://developer.apple.com/documentation/activitykit/starting-and-updating-live-activities-with-activitykit-push-notifications)),
WidgetKit's [Adding interactivity to widgets and Live
Activities](https://developer.apple.com/documentation/widgetkit/adding-interactivity-to-widgets-and-live-activities),
and App Intents' [`LiveActivityIntent`](https://developer.apple.com/documentation/appintents/liveactivityintent)
and [`AudioRecordingIntent`](https://developer.apple.com/documentation/appintents/audiorecordingintent).
