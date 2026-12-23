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
