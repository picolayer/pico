# Requests

Everything asked for, in the order it was asked, ticked when it's built and running. Plans that
live in `design.md` say so.

## 2026-12-03

### Cards
- [x] Basic cards plain, no glow; cards never opened get a "new" tag; urgent ones a red warning triangle.
- [x] Clicking an open card closes it.
- [x] Long replies keep their full text on the card.
- [x] Pills (project, issue, PR) the same height, with a large radius.
- [x] PR and issue pills on decision cards whenever a PR or issue is involved.
- [x] Hover effects on every button.
- [x] Request rows newest first, like cards.
- [x] A request row stays animated while its tasks work.
- [ ] Dependencies between issues and PRs shown visually on cards (issue ← PR, stacked PRs), so they're quick to grasp.

### Decisions
- [x] Decisions arrive complete: the cause (your choice, a bug, an outside change) and how the agent knows.
- [x] Each option's pros and cons (cost, speed, risk, effort, whether it can be undone), behind a scales icon per option.
- [x] "Ask about this…": a short chat answered by a model with more context, where you can also decide.
- [x] A question typed as a reply is never taken as the answer.
- [x] Info you asked for is shown in sight, not behind Details.
- [x] The question names the concern, not the list of options; context is only what you don't already know.
- [x] An option to hand a problem to the PR's or issue's author, with a drafted message.
- [x] "Remember for" row removed (revisit later; noted in `design.md`).

### Look
- [x] Clean white/black/grey modern look; colour only for icons and chips.
- [x] Sans-serif everywhere except code and terminal output.
- [x] Normal arrow cursor; the hand only on links.
- [x] Removed the "stop all" button (⌘. still stops everything).
- [x] Fixed the broken chat icon.
- [x] Chat "looking into it…" animates.
- [x] Footer row always visible; card opening smoothed (best guess from the recording).

### Words
- [x] No "worker" or other internals in what you read ("Resolve …", not "The worker resolves …").
- [x] Gender-neutral wording; never guess gender from names.
- [x] Agents give direct links whenever they can, and links are clickable.
- [x] Short Notion-like mentions with an icon for PRs, issues, Jira, Linear, Slack threads.
- [x] Better Stack incidents always linked, as short mentions.
- [x] AWS resources called by name and linked to their console page.

### Startup and usage
- [x] Faster, never-blank startup (cached brief).
- [x] Usage card clear about whether the other account has usage; no meaningless green check.

### Slack
- [x] Live Slack over Socket Mode: DMs, @mentions, threads you're in, chosen channels; one workspace.
- [x] Triage, plus drafted replies sent only when you tap Send.
- [x] Settings window with Slack set-up (gear icon, menu bar's Settings…).
- [x] Sending to Slack when asked from the chat: drafts you send.
- [x] Slack drafts formatted for people: @Name first, paragraphs, questions as a list, each with its context.
- [x] Workers can read Slack and find people (`monism slack read/who/draft`).

### Work products
- [x] Write-ups and findings surfaced on cards, with a Read button.

### Plans (in `design.md`)
- [x] Orca / T3 Code / Rex integration: find their state, control them, hand over both ways (step 10).
- [x] Memory from past sessions: index, search, verified facts that are re-checked (step 11). Not built yet.
- [x] People across GitHub, Slack, email, Better Stack, with avatar pills and a pop card (step 12). Not built yet.

### Housekeeping
- [x] Commit and push (`7b3311a`).
- [x] Commit and push Slack, spaces, Later, history and the rest (branch `slack-spaces-later-history`).
- [x] Commit the island and the text-table fix (branch `slack-spaces-later-history`, not pushed).
- [x] Track every request in this file and tick it when done.

### Prompt and Settings
- [x] Settings as a tab in the panel, not a separate window.
- [x] Recognisable links pasted into the prompt become short mentions.
- [x] Attach files: paste images from the clipboard, a paperclip on the right of the prompt, drag and drop, copy and paste.
- [x] Suggestions while typing: known people, file paths and other things, accepted with Tab.
- [ ] Later: suggest a whole prompt from what's typed and what's on the clipboard. Plan in `design.md` (step 13).

### Onboarding, capture, plugins
- [ ] Onboarding: monism asks for access to your tools, indexes what it can reach, and puts up first cards (from existing agent sessions, tasks, notes). Plan in `design.md` (step 14).
- [ ] Capture: send in thoughts, notes, ideas, notifications; monism organises them into the right place (Notion, Apple Reminders, Calendar, …). Plan in `design.md` (step 15).
- [ ] Plugins: others can personalise monism and add integrations (Rex, Microsoft Teams, Discord, …). Plan in `design.md` (step 16).

### Slack, more
- [x] Cards from Slack show a small Slack icon that opens the source message.
- [x] An @mention in a sent Slack reply notifies the person (it went out as plain text).
- [x] Learn your writing style from your Slack messages and write drafts the same way.

### Projects
- [x] One project, one name: "Amplified/monorepo" and "monorepo" are the same project; find why they split.
- [x] Rename a project, or move a card to another project, by asking monism or right-clicking a card; monism learns from it.

### Reminders
- [x] When something needs your response (an active incident, a decision, a reply waiting to be sent), monism keeps reminding you until it's handled.

### Prompt and reader, more
- [x] A Send button on the main prompt and on the card's mini chat, for people who don't press Return.
- [x] The mini chat shows bold and other formatting, not `**…**`.
- [x] Tables in write-ups (markdown) are drawn as tables.

### Credentials
- [x] When credentials expire (AWS first, then other apps), one tap renews them, and the work that needed them picks up again.
- [ ] AWS access that lasts longer than a day, so the CLI doesn't need signing in every day. Your config is already right (`sso_session` with refresh); the 8-hour limit is IAM Identity Center's session duration, an admin setting (up to 90 days).

### Contexts
- [x] Contexts (work, personal, …) kept apart: monism knows which tools and accounts belong to each (personal Notion through the `ntn` CLI, work Notion through the MCP) and which context each ask is in.
- [ ] Later: enforce it, for privacy (each context only reaches its own tools and data).

### Handled elsewhere
- [x] A decision you settled outside monism goes away: sending a drafted message that hands it to someone settles it, and your own Slack messages naming its PR or issue let monism settle it. Replying yourself in Slack takes down the drafted reply.

### Consistency
- [x] One set of UI rules (`docs/ui.md`): pills one height per kind, no fills except primary actions.

### Sources and spaces
- [x] Cards from Slack show a small black-and-white Slack mark, not a "slack" pill: Slack is where a card came from, never its project.
- [x] A card's project is the work it's about (`monorepo`), inside its space (`Amplified`); the space comes from the project's folder, the Slack workspace, or what you tell monism.
- [ ] Later: a project can be a sub-component of the system (a part of the monorepo), not only a repo.
- [x] New cards marked with a bell-dot icon instead of the "new" pill, switchable back in one place.
- [x] Links in a Slack card's preview show as links, not `[…](…)`.

### Handing work over
- [x] When someone hands you a problem in Slack ("could infra investigate this?"), the draft is a short "on it", and the card offers to start looking into it (find the cause and who to contact) right away.
- [x] Pick several of a card's steps at once (send the short reply and start the research).
- [x] Schedule work for later, or to start when a signal arrives (someone replies, a time passes).
- [x] Dismiss with more choices: dismiss, dismiss and say why (monism learns from it), or bring it back later (in an hour, tomorrow at 9, like Slack's reminders).
- [x] "Watch it and remind me when it's merged" waits and comes back then; it never turns into work that reports itself blocked (the incident card that came back).
- [x] A step says what will be true after it ("`t3` runs T3 Code; Tigris becomes `tigris`"), not just the problem; when there are two ways, two steps.
- [x] The reader doesn't show a write-up's title twice.
- [x] Pills (project, PRs, issues) on their own line under the title, so the title has the full width.
- [x] Two identical decision cards from one task (it woke up and asked again): one question per task, in its newest words.
- [x] A link inside bold text in a write-up is a pill like the others.
- [x] A step that can only happen after something else ("Recheck after promotion") watches for that and starts then, instead of starting now and coming back "blocked".

### Slack to-dos
- [ ] What you add to your to-dos in Slack (saved for later, reminders) or send to yourself becomes a card; when it's done, monism checks it off in Slack. Plan in `design.md` (step 18).
- [x] A failing check says how to fix it ("watchtower doesn't resolve" comes with the fix), and the card offers it.
- [x] Tables with an empty first header cell render as tables.
- [ ] Agents can search Slack (`monism slack search`) for messages that help; work started from a Slack card gets the message's link. *(running; search needs the Slack app reinstalled with the new manifest)*
- [x] What a step will ask (and other text in the reader) shows links as short pills and `code` in monospace on a light background.
- [x] No flying animation when a request finishes (it was abrupt and confusing).

### Short-lived work
- [x] A finished task's card recommends Done; its steps are only what's left of that work (delete the local branch), never unrelated moves ("move 130 files onto a fresh branch").
- [ ] Agents live as short as they can: monism gives each the context it needs, so work is quick to resume or hand to another model, and hallucinates less. Long sessions only where they pay off. Plan in `design.md` (step 17), with benchmarks to decide which tasks get which.
- [x] "t24" in what you read is a pill: what the task did and its status, in a pop-up; agents name work by what it did.
- [ ] Related tasks (one started from another's card) form a thread, shown together. *(the task pill shows its thread; grouping threads in the tasks view is next)*
- [x] "Done" instead of "Dismiss" where that's what you mean.
- [x] Cards follow their PRs: when a PR merges or closes, its card goes on its own (and says so in history).
- [x] History that's useful: past cards and what was done with them (done, sent, not needed and why, merged). Clear words for what cards, tasks and history are; more tabs if needed.
- [x] A worker using Claude Code's AskUserQuestion never shows as raw JSON: it asks the proper way (a decision card).

### Reading files
- [x] A `.txt` with a table in it (a database's printout, `a | b` over `---+---`, or boxed in `+---+`) shows as a table, and the file's line breaks are kept.

### Island
- [x] An island mode: monism lives in the notch (or a pill where the notch would be), only for monism's own work, not music and the rest. Collapsed, glowing points beside the notch say what's running and what needs you; moving the mouse there opens the list and the prompt. Black, neon accents, smooth animation. Panel or island, chosen in Settings.
- [ ] Next for the island: answer permission requests right in it (Allow or Deny), an island per running task, sensitivity settings, hidden from screen sharing. Plan in `design.md` (The island).
