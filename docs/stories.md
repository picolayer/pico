# Stories, worked through

Where it wasn't clear how something should work, it was worked through as a user story, the best way
picked, and written down here instead of asked, so it can be refined later. [model.md](model.md) is
the design these follow; [features.md](features.md) is what's built.

Each says what someone is trying to do, the ways it could work, which was picked and why, and what
would make us pick again.

## Settings: the hub's or this Mac's?

_I choose how long I have to take an answer back. I expect my phone to follow it too._

- **Everything in `config.toml`**, as now: one file you can edit, but it's the Mac app's: the iPhone
  can't read it, and the hub, which holds the answers, would need the app running to know it.
- **Everything in the hub**: one place, but a theme or a hotkey belongs to one device, and the file you
  can edit by hand would go.
- **Picked: by what it's about.** How Pico works (holds, what work may do, projects, agents, Slack) is
  kept by the hub, in its log, the same on every device. How one device looks and behaves (theme,
  hotkey, view, how cards look) stays in that device's own settings: `config.toml` on the Mac. Settings
  shows both side by side, and nobody has to know which is which.
- **Pick again if** people want to edit the hub's settings as a file: it could be written out as one
  and read back.

## Codex: how is it driven, and what may it do?

_I have Codex beside Claude Code. I expect the same from both: it works in its own checkout, commits,
and asks me only for what could reach outside._

- **`codex exec`**, one command per run: simple, but it can't ask anything (what it may not do just
  fails) and says nothing of the plan's limits.
- **The app server with Codex's own sandbox settings** (`workspace-write`): whatever `config.toml` says
  joins in, a deny list for private files doesn't fit in it, and a run that ignores Pico's settings
  looks like any other.
- **No sandbox, asking for every command**: like Claude Code, but Codex asks for many more.
- **Picked: the app server, under permissions of Pico's own**: it reads anywhere but what's private,
  writes only in the task's folders, has no network, and asks to go further. Pico checks that Codex took
  them, and doesn't run one that didn't. Commits are asked for (the repository's `.git` is outside the
  sandbox), and Pico's rules answer: a plain `git add` or `git commit` in the task's own checkout goes
  ahead, unless the repository has hooks.
- **Pick again if** Codex's permission profiles (new in 2026) change shape, or work needs the network
  so often that asking for each command gets in the way.

## Out of usage: what do I see, and what happens to the work?

_I hand off five things in the evening. Two hours in, Claude's five hours are used up. In the morning
I expect them done, not five cards telling me the same._

- **A card for each piece of work that stopped**, with Try again: what Legacy first did. The same
  fact five times, and nothing goes on until you click.
- **Try each again on a timer**: no fact kept anywhere, and an agent started every few minutes just to
  be told no.
- **Picked: it's the account's state, not the work's.** A run that's refused is put back in the queue as
  if it hadn't started: no card, and not one of its tries. The account is out, until the time the agent
  gave; each thing that waits says for what. The hub wakes at that time (it asks nobody meanwhile), and
  starts one run first: the rest follow once it has gone well. An agent that doesn't say when is tried
  again in 15 minutes, and Pico says "trying again", never "back".
- **Where it's said: one line under the inbox**, not over it, so no row moves as it comes and goes. It
  says who is out and until when, and how many wait; a click lists them. Try Now is for when you know
  better (you bought more). With "Resume when usage is back" off, nothing starts until you click Resume.
- **Pick again if** what waits gets long enough to need sorting: it would be a filter of the inbox.

## Which agent does it?

_I have both. I want Claude Code to do my work, and Codex to keep it moving when Claude is out. For one
client's code, only Claude._

- **The lead picks for each task**: it could weigh the work, but you couldn't tell why, and a guess
  would decide whose account pays.
- **An ordered list of agents, models and rules**: says anything, and needs a manual.
- **Picked: one agent for Pico's lead and one for work**, each with a model and an effort. Nothing
  chosen is the first that's installed and signed in (Claude Code before Codex), at its own default
  model and effort, and Settings says what that is now. Three rules on top: an agent
  can be **kept to projects** (it takes only those; the others take the rest, whatever else is set);
  another agent **may stand in** when yours is out, only if you say so, as its account pays; and the
  last of each limit can be **kept for critical work**. It's one function of the settings and the
  accounts (`pick.rs`), and what it says is why something waits.
- **Kept for critical work**: P0, or P0 and P1, for the last 10 to 50% of each limit. Pico's lead isn't
  held to it: it costs little, and without it you couldn't say what's critical. Run Now, on what waits,
  makes that piece of work critical; with the account all the way out there's nothing to run it on, so
  it isn't offered.
- **Pick again if** the lead learns which agent suits what: it could then suggest one, on a card.

## What's left, by the gear: which number?

_I glance at the top of Pico to see if I can hand off something big._

- **Every limit of every account**: four numbers, and you work out which matters.
- **An average**: a number nobody is held to.
- **Picked: the one that stops the next piece of work first**: the tightest limit of the account it
  would go to, used or left as you choose. With nothing left, how long until there is. Under the
  pointer, which it is, when it resets, and, if that was said over an hour ago, how long ago.
- **Never an agent run to find out.** What the agents say as they work is kept. Otherwise Pico asks the
  agent's own program, as it does for whose account it is: when Settings shows it, or Pico comes up and
  hasn't asked for ten minutes. Claude Code says its limits only while it works, so what you use outside
  Pico shows with its next run.

## Where usage went: how is it counted?

_On Friday I want to know what the week's usage went to, and what I spent my own time on._

- **Add it up from the log when asked**: nothing more to keep, and slower every month.
- **Picked: kept by the hour as it happens**, for 30 days, so a report is a sum of at most 721 hours.
  Each thing is counted once: a run for its task; the lead's step for the work it started, shared
  evenly, or as "Talking with Pico". So the tasks, and the projects, add up to the whole; cards say
  what led to each, and don't.
- **What an agent doesn't say isn't made up.** Codex gives no cost: it's "—", and a sum with some of it
  is "$1.20+". Runs from before this was kept aren't in it.
- **Your time** is a card open with Pico in front of you, at most 10 minutes a look (you may have gone
  for coffee), and the time between keys while you write (over 30 seconds is thinking, or lunch). It's
  only ever counted here, on your Mac, in Pico's own log.
- **Waited** is how long work stood still for your answer: two questions at once are waited for once.
- **Pick again if** agents say what each part of a run cost: it could go to what it was for.

## Signed out: who signs in?

_Claude's sign-in expired overnight. I want to be back at work in one click._

- **Say what to type in a terminal**: what Pico did. Correct, and a chore.
- **Pico's own sign-in**: it would hold the account's keys, which it never should.
- **Picked: Sign In runs the agent's own sign-in**, which opens your browser. Pico waits for that program
  to end, asks it who's signed in, and goes on with what waited. It never sees a password or a token.
  The command to do it by hand is there too, for when that fails. An agent you chose that's signed out
  says so before you hand it anything.
