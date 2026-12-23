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
