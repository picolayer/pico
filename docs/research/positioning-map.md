# Positioning map: agent harnesses and ADEs vs pico

*As of 2026-12-06. Pico is the app in this repo (still `monism` in parts of the code).*

## Headline

- **On the main map, pico sits in the lead agents' corner** (Map A): you delegate, and it covers your
  workday, not one repo. That corner filled up between July and November 2026: OpenAI dots, Amp's
  Puck, Devin Bots, Cursor Projects and Claude Code Projects all moved in, and OpenClaw sits above
  them. "A lead agent over many agents" alone doesn't set pico apart any more.
- **Where the agents run splits that corner** (Map B). Every neighbour runs in its vendor's cloud,
  except OpenClaw, which runs locally but talks to you in chat. Pico is alone in *local, and only
  what needs you*. The nearest local tools, Orca and OpenClaw, are moving up towards it.
- **Whose agents it runs is pico's gap** (Map C). The vendor leads drive only their own agent. The
  workbenches (Orca, T3 Code, Conductor, JetBrains Air) drive almost any agent, but have no lead you
  talk to. Pico runs two vendors' agents. The corner for *a lead over anyone's agents* holds only
  OpenClaw; ACP workers (already planned) would put pico there.
- **The one spot nobody else holds** is Map A's top-right and Map B's top-left together: a local
  lead that sees your whole workday and shows you only decisions, with proof. Email (up on Map A) and
  ACP workers (right on Map C) are the two moves that widen it.

## Contents

1. [The three maps](#1-the-three-maps)
2. [Axes and how each tool was scored](#2-axes-and-how-each-tool-was-scored)
3. [Placement table](#3-placement-table): every tool, its scores on each map, one line why, sources
4. [Where pico is, and the open space around it](#4-where-pico-is-and-the-open-space-around-it)
5. [How this was made](#5-how-this-was-made)

## 1. The three maps

Each tool is one mark. **Shape and colour give the group:**

- ● **Agent harness or CLI**: an agent loop you run and steer (Claude Code, Codex CLI, Aider...).
- ■ **ADE**: an environment where you run and watch agents, from editors and workbenches to cloud
  agents that hand back PRs (Cursor, Conductor, Orca, Devin, Copilot's coding agent...).
- ◆ **Lead agent or always-on assistant**: one agent you talk to, which runs others for you (Claude
  Code Projects, Devin Bots, OpenAI dots...). This is pico's own category, so it gets its own colour.
- ★ **pico**, in pico teal.

A hollow mark with † is retired or closing (Copilot Workspace, Jules). An oval stands for several
tools that score the same; its label lists them. The brief listed OpenClaw and Amp as harnesses;
they're plotted as lead agents because that's how they work now (OpenClaw is an assistant you chat
with that delegates to coding agents; Amp says "the coding agent is dead" and leads with Puck and
Spaces). PNG copies are next to the SVGs in [positioning-map/](positioning-map/).

### Map A: who drives, and how much of your day it covers

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="positioning-map/map-a-dark.svg">
  <img alt="Map A: who drives (hands-on to delegate) against scope (one coding session to your whole workday). Harnesses and editors sit bottom left, workbenches in the middle, cloud agents to the right, and lead agents in the top-right corner with pico, OpenAI dots, Amp, Devin Bots, Cursor Projects, Claude Code Projects and OpenClaw." src="positioning-map/map-a-light.svg">
</picture>

The field runs along one diagonal: the more you hand over, the more of your day the tool covers.
The dashed lines join one vendor's products, and every lab now stretches from a CLI or editor in the
bottom left to a lead agent in the top right. Pico starts in that corner and has nothing below it.

### Map B: where it runs, and what reaches you

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="positioning-map/map-b-dark.svg">
  <img alt="Map B: where it runs (your machine to the vendor's cloud) against what reaches you (every session to only what needs you). Pico is alone in the top-left, local and decisions only. The cloud lead agents sit top right; local workbenches and CLIs bottom left; cloud async agents to the right. Arrows show Claude Code Projects moving left and Orca moving up." src="positioning-map/map-b-light.svg">
</picture>

The top-right is the labs' lead agents. The bottom-left is everything local, where you still watch
sessions. Pico is the only tool in the top-left. The arrows mark the two moves that would crowd it:
Claude Code Projects can already run a thread on your computer, and Orca has a phone "Needs you"
list and an experimental coordinator.

### Map C: whose agents it runs, and how much it orchestrates

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="positioning-map/map-c-dark.svg">
  <img alt="Map C: whose agents it runs (its own only to any vendor's) against orchestration (one session to a lead agent as the interface). Vendor lead agents sit top left, own agent only. Workbenches that run any agent sit middle right, with no lead. OpenClaw is the only tool top right. Pico is top centre with two vendors, and an arrow shows planned ACP workers moving it right." src="positioning-map/map-c-light.svg">
</picture>

The labs climbed straight up the left edge: their leads run only their own agent. The workbenches
went right, to any agent, but stopped at "agents can start agents". Pico is between them, with a
lead and two vendors.

## 2. Axes and how each tool was scored

Each axis runs 0 to 10 with an anchor at 1, 3, 5, 7 and 9 (the tick labels on the maps). A tool
scores the anchor its *flagship surface* matches, nudged by up to ±0.5 for what it adds or lacks.
Where a vendor ships a separate lead-agent product (Claude Code Projects, Cursor Projects, Devin
Bots, OpenAI dots), that product gets its own mark. Scores are judgements against these rubrics,
not measurements: read them as ±0.5.

### Map A

**X: who drives.** How much you steer the work, from hands-on to supervising outcomes.

| Score | Anchor | Looks like |
|---|---|---|
| 1 | It assists in your editor | You type; it completes or edits where you're looking |
| 3 | You steer one agent | One agent session, turn by turn, in a terminal or IDE |
| 5 | You run parallel sessions | Several agents side by side; you review each session and diff |
| 7 | A task comes back as a PR | You assign an issue or task; it runs on its own and opens a PR |
| 9 | A lead brings you decisions | You state goals; one agent plans, delegates, follows up and brings only what needs you |

**Y: scope.** How much of your work it can see and act on.

| Score | Anchor | Looks like |
|---|---|---|
| 1 | One session, one repo | One conversation about one codebase |
| 3 | Parallel tasks, a few repos | Several tasks at once, usually a worktree each |
| 5 | Many repos, issue trackers | Work from GitHub, Linear or Jira across repos |
| 7 | Team channels, schedules | Slack or Teams as inputs and outputs, scheduled runs |
| 9 | Your messages, promises, code | Your own Slack DMs, email or calendar, your follow-ups, and code across projects |

### Map B

**X: where it runs.** Where the agents execute and where the product keeps its state.

| Score | Anchor | Looks like |
|---|---|---|
| 1 | Local only | On your machine; nothing of yours lives on the vendor's servers (models aside) |
| 3 | Local, optional relay | Local, with an optional cloud relay or cloud workspaces |
| 5 | Both | Local and cloud are equal options |
| 7 | Cloud first | Cloud by default; local runners or a connected computer are optional |
| 9 | Cloud only | Runs in the vendor's VMs |

**Y: what reaches you.** What you have to look at to know where things stand.

| Score | Anchor | Looks like |
|---|---|---|
| 1 | The live session | You watch the terminal, transcript and diffs as they stream |
| 3 | Sessions + status | Sessions side by side, with status or notifications for the one that needs you |
| 5 | A "needs you" list | A list or inbox of what needs you, but each item opens into the full session |
| 7 | PRs and reports | Work arrives as a PR or a report; the session is there if you ask |
| 9 | Decisions, proof | Only decisions and finished work with proof; transcripts aren't the interface |

### Map C

**X: whose agents it runs.** How many vendors' coding agents it can drive. Models don't count:
a harness that runs any model is still one agent.

| Score | Anchor |
|---|---|
| 1 | Its own agent only |
| 3 | Two vendors' agents |
| 5 | Three or four |
| 7 | Five or more named agents |
| 9 | Any agent (ACP, or any CLI) |

**Y: how much it orchestrates.**

| Score | Anchor | Looks like |
|---|---|---|
| 1 | One session | One agent, perhaps with subagents inside it |
| 3 | Parallel sessions | Several agents you start and juggle yourself |
| 5 | Agents start agents | Agents can start and steer others, experimental or as an add-on |
| 7 | A coordinator feature | A coordinator agent is a main feature, beside the sessions |
| 9 | The lead is the interface | You mostly talk to one lead; the workers are behind it |

## 3. Placement table

Coordinates are (x, y) on each map; `–` means the tool isn't on that map, and `*` means it's inside
an oval (the oval's centre is given). Group: harness, ADE or lead agent, as in §1.

<!-- table:start -->
| Tool | Group | A: drives, scope | B: runs, reaches you | C: agents, orchestration | Why it sits there | Sources |
|---|---|---|---|---|---|---|
| **pico** | pico | 9.4, 8.6 | 1.0, 9.2 | 3.0, 9.4 | One lead you talk to; it runs Claude Code and Codex in all your repos, reads your Slack (DMs, threads, promises), and shows only cards and decisions, never transcripts; a local daemon on your Mac, iPhone over Tailscale; no email yet, two worker agents | [README](../../README.md), [design](../design.md) |
| **Aider** | harness | 1.3, 1.0 | 1.2, 1.3* | 0.8, 1.5* | A pair programmer in your terminal: you add files and approve each edit, every change is a git commit; no release since Feb 2026 | [modes](https://aider.chat/docs/usage/modes.html), [PyPI](https://pypi.org/project/aider-chat/) |
| **Gemini CLI** | harness | 3.0, 1.5 | 1.2, 1.3* | 0.8, 1.5* | One agent in your terminal; consumer access moved to the Antigravity CLI on Jun 18, 2026 (API keys still work) | [Google](https://developers.googleblog.com/an-important-update-transitioning-gemini-cli-to-antigravity-cli/) |
| **Claude Code** | harness | 3.6, 2.4 | 1.2, 1.3* | 0.8, 1.5* | You steer one session turn by turn; subagents and experimental agent teams inside it; also IDE, desktop, web and phone surfaces | [overview](https://code.claude.com/docs/en/overview), [agent teams](https://code.claude.com/docs/en/agent-teams) |
| **Codex CLI** | harness | 3.3, 2.0 | 1.2, 1.3* | 0.8, 1.5* | You steer one session; subagents on by default; Apache-2.0 | [subagents](https://learn.chatgpt.com/docs/agent-configuration/subagents), [repo](https://github.com/openai/codex) |
| **OpenCode** | harness | 3.9, 1.6 | 1.2, 1.3* | 0.8, 1.5* | A TUI agent for any model; background subagents, no worktrees; one session | [agents](https://opencode.ai/docs/agents/) |
| **Goose** | harness | 4.6, 3.2 | 1.2, 1.3* | 0.8, 1.5* | A general local agent, autonomous by default, with scheduled recipes and MCP extensions beyond code | [permissions](https://goose-docs.ai/docs/guides/goose-permissions), [AAIF](https://aaif.io/projects/goose) |
| **Cline** | harness | 3.6, 3.8 | 1.2, 1.3* | 0.8, 1.5* | A VS Code agent and CLI you approve step by step; its Kanban runs agents in worktrees, connectors reach Slack and Linear | [Kanban](https://cline.bot/blog/announcing-kanban), [CLI](https://cline.bot/cli) |
| **Zed** | ADE | 1.8, 2.6 | 1.3, 2.5 | 8.6, 3.0 | An editor; parallel agent threads in one window, its own agent or any ACP agent; no coordinator | [parallel agents](https://zed.dev/blog/parallel-agents), [docs](https://zed.dev/docs/ai/parallel-agents) |
| **Cursor (Grok Build)** | ADE | 2.5, 3.2 | 3.6, 2.6 | 0.8, 3.6* | Editor first; Cursor 3's Agents Window runs its own local and cloud agents across repos; renamed Grok Build under SpaceX | [Cursor 3](https://cursor.com/blog/cursor-3), [Grok Build](https://docs.grok.com/build.md) |
| **Copilot Workspace** † | ADE | 4.3, 2.0 | – | – | Issue → spec → plan → code, with you editing each step; the preview ended May 30, 2025, succeeded by the coding agent | [GitHub Next](https://githubnext.com/projects/copilot-workspace) |
| **Kiro** | ADE | 4.0, 2.7 | 1.6, 2.1 | – | A spec-driven IDE: you approve requirements, design and tasks, then the agent works through them | [kiro.dev](https://kiro.dev/) |
| **Warp** | ADE | 3.0, 2.9 | 2.0, 1.9 | – | An agentic terminal where you prompt and watch agents; client AGPL since April | [open source](https://www.warp.dev/newsroom/2026/4/28/warp-open-sources-its-agentic-development-environment) |
| **Antigravity** | ADE | 5.6, 3.0 | 2.6, 3.0 | 0.9, 6.0 | Google's agent-first desktop, CLI and SDK: an orchestrator with parallel subagents and scheduled tasks, Gemini only, local first | [TNW](https://thenextweb.com/news/google-antigravity-2-desktop-cli-sdk-io-2026), [pricing](https://antigravity.google/pricing) |
| **Devin Desktop (ex-Windsurf)** | ADE | 4.8, 3.6 | 3.4, 3.3 | 0.8, 3.6* | Windsurf renamed on Jun 2, 2026; the Agent Command Center is its default view, local and cloud Devins side by side | [FAQ](https://docs.devin.ai/desktop/devin-desktop-faq), [blog](https://devin.ai/blog/windsurf-is-now-devin-desktop) |
| **Sculptor** | ADE | 5.0, 2.5 | 1.2, 3.1 | – | Parallel agents, each in an isolated copy of the repo, with a Pairing Mode; research preview | [Imbue](https://imbue.com/sculptor/), [repo](https://github.com/imbue-ai/sculptor) |
| **Conductor** | ADE | 5.4, 3.9 | 2.4, 3.7 | 5.6, 5.2 | A Mac app for parallel Claude Code, Codex, Cursor and OpenCode agents in isolated workspaces; agents can start agents since 0.95 (its agent-skill doc still says only you create workspaces); bought by Meta Nov 4 | [docs](https://www.conductor.build/docs), [0.95](https://www.conductor.build/changelog/0.95.0-agents-that-manage-your-local-workspaces), [TechCrunch](https://techcrunch.com/2026/11/04/meta-acquires-ai-coding-startup-conductor/) |
| **T3 Code** | ADE | 5.9, 4.3 | 1.5, 3.9 | 9.2, 5.3 | A local control plane for Claude Code, Codex, OpenCode and any ACP agent; worktree threads, cross-provider delegate_task; push to the phone; no Slack | [README](https://github.com/pingdotgg/t3code), [subagents](https://github.com/pingdotgg/t3code/blob/main/docs/user/subagents.md) |
| **Orca** | ADE | 6.2, 5.4 | 2.5, 4.6 | 9.6, 6.0 | An agent IDE for 27-35+ agents in parallel worktrees; experimental coordinator; Orca Bots asked from Slack, Linear, GitHub; phone 'Needs you' list | [orchestration](https://orca.dev/docs/cli/orchestration), [bots](https://orca.dev/bots), [README](https://github.com/stablyai/orca) |
| **JetBrains Air** | ADE | – | – | 8.6, 6.9 | Directs and orchestrates several vendors' agents in JetBrains IDEs over ACP, with team governance; early access | [JetBrains](https://blog.jetbrains.com/blog/2026/09/22/introducing-jetbrains-air/) |
| **Codex cloud** | ADE | 7.5, 4.0 | 9.2, 6.4* | 0.8, 3.6* | Parallel cloud tasks that come back as PRs; @ChatGPT in Slack; worktree chats in the app | [docs](https://learn.chatgpt.com/docs), [OpenAI](https://openai.com/index/codex-for-knowledge-work) |
| **Jules** † | ADE | 7.4, 3.1 | 9.2, 6.4* | 0.8, 3.6* | Assign a task, get a PR; read-only since Nov 11, closes Dec 31, 2026, folded into Antigravity | [changelog](https://jules.google/docs/changelog/) |
| **Copilot agent + Agent HQ** | ADE | 7.7, 4.8 | 9.2, 6.4* | 5.0, 4.2 | Assign an issue, get a draft PR from a sandbox; Agent HQ runs Claude and Codex beside Copilot; Copilot projects across repos; Slack, Teams, Linear, Jira triggers | [risks](https://docs.github.com/en/copilot/concepts/agents/coding-agent/risks-and-mitigations), [Agent HQ](https://blog.github.com/news-insights/company-news/pick-your-agent-use-claude-and-codex-on-agent-hq/) |
| **Kiro autonomous agent** | ADE | 7.5, 5.6 | 9.2, 6.4* | 0.8, 3.6* | Up to 10 concurrent sandboxed tasks that open PRs for review; Slack, Jira, GitHub; preview | [Kiro](https://kiro.dev/blog/introducing-kiro-autonomous-agent/) |
| **Devin** | ADE | 8.0, 5.0 | 9.2, 6.4* | 0.8, 3.6* | A cloud engineer agent on its own VM, assigned from Slack, Linear or Jira; results come back as PRs | [docs](https://docs.devin.ai/), [pricing](https://devin.ai/pricing) |
| **Warp Oz** | ADE | 7.7, 6.3 | 8.0, 5.5 | 5.0, 6.8 | Cloud orchestration over Claude Code, Codex and Warp Agent, with parent and child agents; Slack, Linear, GitHub; Factories bill per agent-hour | [Oz](https://warp.dev/blog/multi-harness-cloud-agent-orchestration), [pricing](https://www.warp.dev/pricing) |
| **Factory** | ADE | 8.3, 6.0 | 5.6, 6.0 | 0.9, 6.8 | Droids across CLI, desktop, Slack, Teams, Jira, Linear and CI; Missions add an orchestrator with worker and validator roles; local or cloud | [Missions](https://docs.factory.com/missions/overview), [factory.com](https://factory.com/) |
| **Claude Code Projects** | lead agent | 8.7, 6.9 | 7.8, 7.8 | 0.9, 8.9* | A coordinator conversation starts parallel threads across repos and 'sees what threads report back, not every step'; Waiting on you; cloud by default, a thread can run on your computer; Slack only through the separate Claude Tag | [docs](https://code.claude.com/docs/en/claude-projects), [blog](https://claude.com/blog/projects-redesigned) |
| **Cursor Projects** | lead agent | 8.4, 7.4 | 7.2, 7.0 | 0.9, 8.9* | A coordinator that doesn't write code itself, with shared context; subscribes to Slack channels, PRs and schedules; cloud first | [docs](https://docs.grok.com/build/agents-window/agent/projects.md) |
| **Devin Bots** | lead agent | 9.3, 7.5 | 9.5, 8.7 | 0.9, 8.9* | Persistent leads over teams of Devins, each on its own cloud VM; reached in Slack or iMessage; a 'Needs You' inbox of decisions and PRs | [devin.ai/bots](https://devin.ai/bots), [Fortune](https://fortune.com/2026/11/17/exclusive-cognition-bets-on-devin-bots-coding-agents-in-challenge-to-anthropics-duet-and-openais-dots/), [The New Stack](https://thenewstack.io/cognition-devin-bots-management/) |
| **OpenAI dots** | lead agent | 9.1, 9.2 | 8.6, 8.3 | 0.9, 8.9* | An always-on agent in ChatGPT, Slack, Teams and voice; hands heavy work to Codex or ChatGPT Work, checks it and reports back; cloud, can connect your computer | [docs](https://learn.chatgpt.com/docs/dots.md), [OpenAI](https://openai.com/index/introducing-dots/), [TechCrunch](https://techcrunch.com/2026/09/29/openai-launches-dots-its-bubbly-agentic-avatar/) |
| **Amp (Puck, Spaces)** | lead agent | 8.9, 8.1 | 7.5, 6.5 | 0.9, 8.9* | Began as a CLI; now cloud-first (Orbs, local Runners). Puck is a personal assistant that starts and tracks agents, also in Slack; Spaces coordinate agents for you | [Puck](https://ampcode.com/news/meet-puck), [Spaces](https://ampcode.com/news/spaces), [Slack](https://ampcode.com/docs/puck/slack-integration) |
| **OpenClaw** | lead agent | 7.6, 9.4 | 1.6, 4.8 | 7.4, 8.6 | A personal assistant on your computer that you chat with from 30+ apps (Slack, WhatsApp, iMessage...), with email and calendar tools; delegates to Claude Code, Codex, Gemini CLI over ACP; replies arrive as chat | [openclaw.ai](https://openclaw.ai/), [channels](https://docs.openclaw.ai/channels), [ACP agents](https://docs.openclaw.ai/tools/acp-agents/) |
<!-- table:end -->

## 4. Where pico is, and the open space around it

**Where pico is.** Top-right on Map A (9.4, 8.6), top-left on Map B (1.0, 9.2), top-centre on Map C
(3.0, 9.4). In words: a lead you talk to, covering your messages and your code across projects,
running on your Mac and showing you only decisions, over two vendors' agents.

**Its neighbours, and what separates them.**

| Neighbour on Map A | What separates it from pico |
|---|---|
| OpenAI dots | Runs in OpenAI's cloud; drives only Codex and ChatGPT Work (Maps B and C) |
| Amp (Puck, Spaces) | Cloud first; its own agents only |
| Devin Bots | Cloud VMs; Devins only |
| Cursor Projects, Claude Code Projects | Cloud first; each drives only its own vendor's agent, inside that vendor's app |
| OpenClaw | The closest on Maps A and C, but it talks to you in chat, not cards (Map B, 4.8), and its security record is the year's cautionary tale |

**The open space.**

1. **Local, and only what needs you** (Map B, top-left). Only pico. The nearest local tools are
   OpenClaw (chat) and Orca (a "Needs you" list on the phone, but the desktop is terminals and
   diffs). This is the spot to defend: "the short list of what needs you, with proof, on your own
   machine".
2. **A lead over anyone's agents** (Map C, top-right). Only OpenClaw, which is chat-first. The
   workbenches have the breadth (Orca, T3 Code, Zed and JetBrains Air drive any ACP or CLI agent)
   but no lead you talk to. ACP workers, already planned in [design.md](../design.md), would move
   pico across.
3. **The top of Map A.** dots and OpenClaw sit above pico because they also read email and do
   knowledge work. Email, with the same draft-and-approve flow and promise checks, is the move up.

**What would crowd it.**

- **Claude Code Projects moving left on Map B.** A thread can already run on your computer. If local
  became the default, the only gaps left would be other vendors' agents and your own Slack.
- **Orca or OpenClaw moving up on Map B.** Orca already has a coordinator, Slack bots and a phone
  "Needs you" list; OpenClaw already leads over coding agents. Either one adding decision cards would
  stand right next to pico.

**What not to lead with.** Parallel agents, "a lead over many agents", or agent counts: Map A's
corner holds five funded vendors, and Map C's right side is mostly free workbenches.

**Quiet corners that aren't openings.** Map A's top-left (hands-on, but across the whole workday)
and Map B's bottom-right (cloud, but you watch every session) are empty because nobody wants them,
not because they're unserved.

## 5. How this was made

- **What pico is** comes from this repo: [README.md](../../README.md) and [design.md](../design.md).
- **Tool facts** start from the competitive landscape research of 2026-12-05 (sources read that day;
  that write-up isn't committed to the repo yet). Each placement cites its own primary sources in
  the table, so it stands without it.
- **Re-checked on the web on 2026-12-06:** Claude Code Projects, OpenAI dots, Devin Bots, Windsurf
  becoming Devin Desktop, Orca, Zed's parallel agents, the Gemini CLI move to Antigravity, the end of
  Copilot Workspace, the Jules shutdown, OpenClaw's ACP delegation, Conductor 0.95 and Amp's Puck.
  Two caveats from that pass: secondary sources disagree on when Claude Code Projects launched
  (September or November), which doesn't change its place; and Conductor's own agent-skill doc says
  only you create local workspaces, which sits awkwardly with the 0.95 changelog, so its Map C
  score could be half a point high.
- **Brickyard**, named in the brief, wasn't found: three web searches turned up no AI coding
  product by that name, so it isn't plotted.
- **Left out on purpose:** email and Slack assistants that don't touch code (Claude Duet, Lindy,
  Superhuman), and app builders (Replit, Lovable). They'd sit off these axes. Dead projects other
  than Jules and Copilot Workspace are left out too.
- **Colours** were checked with a colour-vision validator. In light mode the three group colours
  and pico's teal pass; amber and pink fall below 3:1 on white, so every mark carries a visible
  label. In dark mode pico's teal is brighter than the rest on purpose. Shapes carry the group too,
  so colour is never the only cue.
- **To move a mark**, edit its scores and reason in
  [positioning-map/maps.py](positioning-map/maps.py) and run
  `python3 docs/research/positioning-map/maps.py --png`. That redraws the six SVGs and PNGs and
  rewrites the table above.
