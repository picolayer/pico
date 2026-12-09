# User stories

What people come to Pico to do, and how fast each should be. Every element and every detail in
the app should serve one of these; [DESIGN.md](../DESIGN.md) → Details says how. When a detail
can't name its story, it goes. When a story is slower than its target, that's a bug.

Each story has:
- **Target**: how fast it should be, in seconds, clicks or things read. The numbers are goals to
  measure against, not promises of today's app.
- **The path**: the steps, at their fewest.
- **Details it needs**: the small things that make the path fast. These are what to check and build;
  whether each exists today is in [the audit](stories-audit.md).

## 1. Glance: does anything need me?

_I look up from my work and want to know whether to stop._

- **Target**: under 2 seconds, nothing opened, nothing read but a count.
- **Path**: see the island or the menu bar Pico.
- **Details it needs**:
  - The island's points of light say how many and how urgent, in colours that mean one thing each.
  - Pico's pose in the menu bar changes with the brief, so a corner of the eye is enough.
  - Work that's only running never looks like something waiting for you.
  - Nothing lights up for what you've already seen.

## 2. Triage: what needs me, in what order?

_I open the panel with a few minutes to spare._

- **Target**: know what every card is about in under 10 seconds for ten cards, without opening one.
- **Path**: open the panel, read down the list.
- **Details it needs**:
  - The most urgent first; decisions above news.
  - A title that is the concern ("Deploy blocked by a failing check"), not the source.
  - The project and PR or issue chips, so you know where it is without reading.
  - One line of what Pico found; the age; the new mark only on what you haven't opened.
  - The same card never appears twice; related things are one card.
  - Arrow keys move through cards, and the open card follows.

## 3. Decide

_A decision is waiting for me._

- **Target**: one click and under 10 seconds when the suggested option is right; under 30 seconds
  when it isn't; never needing to look elsewhere.
- **Path**: open the card, read the question, pick an option.
- **Details it needs**:
  - The question is the concern itself and says why it's needed: what happened, the cause, how
    Pico knows.
  - The suggested option first, with its reason in a few words.
  - Each option one line: what it does. Pros, cons and whether it can be undone one step away (⚖).
  - What all options share said once, above them.
  - A key for each option, and the suggested one on Return.
  - After deciding: the card hazes with the time to take it back, and the next card is ready.
  - A question typed about it goes to its chat and is answered there, never taken as the answer.

## 4. Ask before deciding

_I don't understand part of a card._

- **Target**: an answer in sight in under 10 seconds, and the decision still one click away.
- **Path**: type in "Ask about this…" on the card.
- **Details it needs**:
  - The answer shows on the card, beside the options, not behind Details.
  - The answer knows more than the card shows (the whole thread, the code, the history).
  - Terms the card uses that you might not know are explained without asking.

## 5. Reply for me

_Someone on Slack asked me something, and Pico drafted the reply._

- **Target**: read, check and send in under 15 seconds.
- **Path**: open the card, read the message and the draft, Send.
- **Details it needs**:
  - Who asked and what, first, with the source's mark.
  - The draft in your voice, editable in place.
  - Send is the main step; taking it back works for a few seconds after.
  - The sender's name opens a DM, links open in Slack.

## 6. Hand off work

_I want something done._

- **Target**: from thought to "On it." in the time it takes to type the sentence; no form, no
  choosing where.
- **Path**: type in the prompt, Send.
- **Details it needs**:
  - The prompt is always there and has focus.
  - Links, people and files become chips as you type; Tab takes a suggestion.
  - The shield says how much the work may do alone, without opening anything.
  - The task's chip under what you asked, with its live status (the chip says it's on it; no words
    needed).
  - Asked twice, it says the work is already running instead of starting it again.

## 7. Check on work

_Something I started a while ago: how far is it?_

- **Target**: under 5 seconds from the panel; no transcript to read.
- **Path**: look at the task's chip, or the Tasks tab.
- **Details it needs**:
  - Status in the chip's icon: running, waiting for you, done, failed.
  - Where it's working (project, branch) and how long it's been.
  - What it's doing now in a few words; the thread one click away.
  - When it's waiting for you, it's a card, not a status you have to find.

## 8. Look back

_What did I decide about that last week?_

- **Target**: found in under 20 seconds.
- **Path**: History, scan by day, or search.
- **Details it needs**:
  - Each entry says what you decided, not only what the card was.
  - Grouped by day; the project chip on each.
  - Opening one shows the card as it was, and what happened after.

## 9. On the phone

_I'm away from the Mac and something needs me._

- **Target**: a decision or reply from the lock screen or the island in under 15 seconds.
- **Path**: the notification or the Dynamic Island, the card, an option.
- **Details it needs**:
  - The notification says the concern, not "New card".
  - The card's screen is the Mac's card: same order, same words.
  - Touch and hold for what the Mac does with a right click.
  - The prompt on screen, as on the Mac, for handing off work.

## 10. Nothing needs me

_The list is empty._

- **Target**: certain in under 2 seconds that nothing's waiting and nothing's broken.
- **Path**: see the empty panel.
- **Details it needs**:
  - Pico, content, and nothing else asking for attention.
  - If Pico can't reach a source, that's said, so empty means empty.
  - Running work still visible, quietly.
