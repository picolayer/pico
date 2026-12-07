# Competitive landscape: pico vs OpenClaw and the agent apps

*As of 2026-12-05. Pico is the app in this repo (still `monism` in the code).*

## Headline

- **"One lead agent over many coding agents, showing you only what needs you" is no longer new.** Since September, Claude Code Projects, Cursor Projects, GitHub Copilot projects, Devin Bots and OpenAI dots have all shipped it. Orca, the most-starred workbench, has an experimental coordinator. The idea alone isn't a moat.
- **Pico's ground is a combination nobody ships together:**
  - a *local*, *cross-vendor* lead (Claude Code + Codex) across all your repos;
  - the user's *own* Slack: drafts in their voice, promise tracking, follow-ups;
  - safety enforced in code against prompt-injected requests (quarantine, `flag_risk`, no acting tools on outside triggers).
- **The nearest rivals:**
  - OpenAI dots: a lead over Codex that lives in Slack, but cloud and OpenAI-only.
  - Orca: free, MIT, 158k stars, coordinator plus Slack bots, but it shows everything and defaults to Full access.
  - Amp's Puck: a lead agent with approved Slack drafts, but cloud and team-first.
  - Anthropic itself: Projects + Duet + Tag together cover most of pico, split across three cloud products.
- **The market wants calm, proof and trust.** The loudest complaints of 2026 are attention ("the human is the bottleneck"), false "done", cost and OpenClaw-style security failures. That's pico's design brief.
- **Gaps to close:** a worktree per worker, email, more worker agents, installable by a second user. **The external risk to plan for:** Anthropic's shifting rules on subscription use by headless tools.

## Contents

1. [Pico, checked against the code](#1-pico-checked-against-the-code)
2. [The market in December 2026, in one page](#2-the-market-in-december-2026-in-one-page)
3. [The competitors](#3-the-competitors): [vendors](#31-the-big-vendors-coding-agents-and-now-lead-agents), [workbenches](#32-parallel-coding-agent-workbenches-and-guis), [cloud platforms](#33-cloud-and-async-agent-platforms-beyond-the-big-vendors), [CLI/IDE agents](#34-cli-and-ide-agents-picos-possible-workers), [personal assistants](#35-personal-always-on-assistants), [work and inbox agents](#36-work-inbox-and-chief-of-staff-agents), [dead or closing](#37-dead-closing-or-absorbed-left-out-of-the-tables)
4. [Market sentiment](#4-market-sentiment)
5. [Where pico fits](#5-where-pico-fits): position, overlaps, gaps, risks, what to build next
6. [Table 1: every project vs pico](#6-table-1-every-relevant-project-compared-to-pico)
7. [Table 2: the market by group vs pico](#7-table-2-the-market-by-group-each-compared-to-pico)

**How this was made.**
- Pico's facts come from this repo's code and docs.
- Competitor facts come from official sites, docs, pricing pages, changelogs and GitHub, plus press for funding and acquisitions, read on 2026-12-05.
- GitHub stars come from the GitHub API that day; nine of them were re-checked by hand.
- The most surprising claims were re-checked at the source: Claude Code Projects, OpenAI dots, Devin Bots, Claude Duet, Cursor's Grok Build docs, the Jules shutdown, and Anthropic's subscription terms.
- Sentiment comes from Hacker News (with points), blogs and newsletters, and X posts as reported in the press. Reddit blocked automated reads, so Reddit appears only through secondary reporting.
- Company numbers (users, revenue) are self-reported unless the source is press. "(uncertain)" marks single secondary sources or sources that conflict.
- Products move weekly in this market, so treat any single number as a snapshot.

## 1. Pico, checked against the code

Pico is still called `monism` in the code (crates, binary, bundle id, docs). Everything below comes from this repo at `601ef14` (version `0.1.0-alpha.11`): `README.md`, `docs/design.md`, `docs/requests.md`, `CHANGELOG.md`, the source under `crates/`, `ui/` and `phone/`, and the open issues ([#2](https://github.com/olekslitus/monism/issues/2), [#3](https://github.com/olekslitus/monism/issues/3)). The repo is private, has one developer, and has been built since 2026-12-02 (33 commits).

### What it is

A local daemon (Rust: tokio, axum, a Turso/SQLite store) and its clients:

- **The Mac app** (Tauri 2 + Svelte 5). It opens as a Spotlight-style panel on ⌥Space, or lives in the notch as the "island". The daemon also serves the panel to a browser, and there's a `monism` CLI. CI builds Linux packages too.
- **The iPhone app** (SwiftUI, iOS 26+). It reaches the Mac over the user's Tailscale tailnet, linked by scanning a code, and gets push notifications straight from Apple's push service, with lock-screen actions.

How the pieces work:

- **The lead.** One agent the user talks to. Every step runs without state: a fresh prompt, one headless `claude -p` call on the user's Claude Code login (Opus by default, no tools, no MCP), and the actions come back as structured output. The Messages API with a key works instead. There's no long conversation to compact, and restarts recover from the store. The model interprets and writes, while code routes reports and answers, builds the brief and enforces safety (`docs/design.md`, Principles).
- **Workers.** The lead calls `start_worker` / `message_worker` / `stop_worker` to run **Claude Code** (stream-json, a report schema enforced through `--json-schema`) and **Codex** (`codex exec --json`, `crates/agents/src/codex.rs`) headless, in any of the user's repos. Several Claude accounts are supported: a session moves to another account when one runs out of usage (`crates/core/src/agents.rs`), and Settings → Usage shows each account's windows.
- **What the user sees.** Cards and decision cards, never transcripts. The brief has four sections: Needs you, In progress, Done (with proof; done without proof is flagged) and Blocked. A decision arrives with its cause, 2-3 options with pros, cons and whether each can be undone, the lead's pick, and an "ask about it" chat. Cards about the same thing are merged (`merge_cards`). Later, history, reminders until handled, a kill switch (⌘.), and P0/P1 notifications batched on change.
- **Slack.** Through the user's own Slack app over Socket Mode: DMs, mentions, threads, chosen channels and group mentions, plus images shared just before a message. Replies are drafted (`draft_reply`) and sent only when the user taps Send. "React ✅" answers with a reaction. "Ask monism" works from any Slack message, privately.
- **Promises and schedules.** A cheap word check finds possible promises in what the user writes in Slack ("will do today"). The lead schedules a check for when it's due and puts up a card if it isn't done (`crates/core/src/promise.rs`). `schedule` / `cancel_scheduled` plus `after` conditions mean "tell me when it merges" waits instead of polling.
- **GitHub.** Every 3 minutes `gh` checks the PRs and issues on open cards. A card whose PRs merged or closed goes away by itself.
- **Learning.** `remember` / `forget` keep rules that come only from the user's own words (Settings → Learned). The writing style is learned from the user's Slack messages (`crates/core/src/style.rs`) and from the edits they make to drafts before sending (the last 12 kept).
- **Safety.**
  - Others' words reach the lead inside `<untrusted>` tags.
  - A step triggered by anyone but the user gets no acting tools (enforced in code, `tools::ACTING`).
  - Requests that carry others' words are checked, and held as a `flag_risk` decision with a safer version.
  - Tapped steps are screened for signs of harm (`crates/core/src/risk.rs`).
  - Messages that look like attacks go to **quarantine**, and sources marked adversarial never reach the model (`crates/core/src/adversaries.rs`).
  - `use_mac` opens or quits apps and opens files and pages, only on the user's own requests.
- **Contexts** (work, personal) are described, and the lead keeps to each one's tools. They're not enforced yet.

### Corrections to the brief

| The brief said | The code says |
|---|---|
| Workers are "Claude Code and others" | **Claude Code and Codex only.** ACP and other agents are planned (`docs/design.md`, Decisions), not built. |
| Work "across all the user's git repos" | True, but workers run in the repo folder itself: **no per-worker git worktree**, so two workers in one repo can collide. Every workbench below isolates by worktree. |
| "Learns writing style" | From the user's own Slack messages (refreshed weekly, 15+ messages) **and** from the edits they make to drafts before sending. |
| "Holds risky requests (quarantine, flag_risk)" | Three layers: `flag_risk` for requests built from others' words, risk screening of tapped steps, and quarantine/adversaries for hostile Slack messages. Plus a structural layer: outside-triggered steps get no acting tools, enforced in code. |
| Not mentioned | iPhone app with push and lock-screen actions; the notch island; GitHub PR/issue sync; multi-account usage handoff; Contexts; `use_mac`. |
| Not mentioned (gaps) | **No email** yet. No monitoring input (Better Stack is planned). No memory from past agent sessions, no Orca/T3 Code/Rex integration, no plugins, no onboarding, no shared team rules, no Linear sync: all designed in `docs/design.md`, none built. |

### Status

Alpha, one user, private. It isn't packaged for other people yet: the iPhone app's push key sits on each Mac, a push relay for other Macs is "the next step" (`docs/design.md`, Phone), and TestFlight is waiting on Apple setup (`docs/requests.md`). That matters for the comparison: everything below is a shipping product, and pico is a working prototype with a sharp point of view.

## 2. The market in December 2026, in one page

1. **Every big vendor now ships "one lead agent over many workers".**
   - Claude Code **Projects** (public beta since Sep 17): a "Project coordinator" starts parallel threads across repos, "sees what threads report back, not every step they take", and has an Overview of "Waiting on you" and "Ready for review" ([docs](https://code.claude.com/docs/en/claude-projects.md), [blog](https://claude.com/blog/projects-redesigned)).
   - Cursor (now Grok Build) **Projects**: a coordinator that "doesn't write code itself" and can watch a Slack channel ([docs](https://docs.grok.com/build/agents-window/agent/projects.md)).
   - **Devin Bots** (Nov 17) "brings you only the decisions that need you, ready to approve in a click" ([devin.ai/bots](https://devin.ai/bots)).
   - **OpenAI dots** (Sep 29) is an always-on agent that hands work to Codex and "reaches out with results or decisions that need you" ([docs](https://learn.chatgpt.com/docs/dots.md)).
   - GitHub **Copilot projects** (Oct 28) run parallel sessions across repos ([GitHub blog](https://blog.github.com/news-insights/company-news/github-universe-2026-evolving-every-layer-of-the-stack/)).

   Pico's coding half is no longer a new idea. What these share: cloud by default, one vendor's agent only, team- or enterprise-first.
2. **Parallel worktree workbenches are a commodity, and free.**
   - Orca has 158k GitHub stars and T3 Code 90k, both MIT and both free ([orca](https://github.com/stablyai/orca), [t3code](https://github.com/pingdotgg/t3code)).
   - bloop shut down Vibe Kanban's company because "the vast majority are free users" ([shutdown](https://www.vibekanban.com/blog/shutdown)).
   - Meta bought Conductor on Nov 4 ([TechCrunch](https://techcrunch.com/2026/11/04/meta-acquires-ai-coding-startup-conductor/)), announced a wind-down, then reversed it nine days later ([changelog](https://www.conductor.build/changelog/0.94.2-conductor-is-back)).
   - Lead/coordinator agents are landing inside workbenches too: Orca, Conductor 0.95, T3 Code `delegate_task`, Paseo, Herdr.
3. **Consolidation.**
   - SpaceX bought Cursor for $60B ([Built In](https://builtin.com/articles/spacex-acquires-cursor-60b-20260616)).
   - Cognition is at $48B ([SiliconANGLE](https://siliconangle.com/2026/09/08/ai-coding-startup-cognition-raises-2b-at-48b-valuation-as-revenue-nears-900m/)).
   - Google is closing Jules on Dec 31 in favour of Antigravity ([changelog](https://jules.google/docs/changelog/)).
   - Roo Code shut down, Kilo Code went to Anaconda, and Augment's agent assets went to Harness.
   - Factory raised at $5B ([The Star/Reuters](https://www.thestar.com.my/tech/tech-news/2026/09/16/ai-coding-agent-startup-factory-triples-valuation-to-5-billion-in-latest-funding-round)).
4. **Personal always-on agents went mainstream and showed the security bill.** OpenClaw became the year's viral open-source assistant, and the year's security cautionary tale: tens of thousands of exposed instances, hundreds of malicious skills, a steady run of CVEs (details in [§3.5](#35-personal-always-on-assistants)). The vendors answered with managed versions: Claude Duet ([9to5Mac](https://9to5mac.com/2026/10/21/anthropic-takes-on-chatgpt-dots-and-meta-muse-with-claude-duet/)), OpenAI dots and Claude Tag in Slack ([Anthropic](https://www.anthropic.com/news/introducing-claude-tag)).
5. **The bottleneck moved to the human.** Review load, interruptions and "AI brain fry" are the year's dominant complaint ([§4](#4-market-sentiment)). A Harvard/Jellyfish study found PRs up 23% but time-to-merge up 49%, with no measurable change in resolved issues ([ComplexDiscovery](https://complexdiscovery.com/harvard-researchers-find-ai-coding-agents-shifted-the-bottleneck-to-code-review/)).
6. **Subscription access is a moving target.**
   - Anthropic blocked third-party use of Claude subscriptions in January and wrote it into policy in February ([The Register](https://www.theregister.com/2026/02/20/anthropic_clarifies_ban_third_party_claude_access)).
   - In May it announced a separate credit for Agent SDK use in third-party tools, then paused it ([The Register](https://www.theregister.com/ai-ml/2026/05/14/anthropic-tosses-agents-into-the-api-billing-pool/5240748), [The New Stack](https://thenewstack.io/anthropic-pauses-claude-agent-sdk-subscription-change/)).
   - Today's terms allow "an end user … signing in to the unmodified Claude Code binary with their own Claude subscription" but bar third parties from routing requests through subscription credentials ([Claude Code legal](https://code.claude.com/docs/en/legal-and-compliance.md)).

## 3. The competitors

Facts below carry their source inline. GitHub stars were read from the GitHub API on 2026-12-05. Revenue, user and valuation numbers are company-reported unless the source is press. "(uncertain)" marks a single secondary source, or sources that disagree.

### 3.1 The big vendors: coding agents, and now lead agents

**Claude Code (Anthropic).**
- **Surfaces.** CLI, IDE extensions, the desktop app (Mac, Windows, Linux beta), the web (claude.ai/code) and mobile ([overview](https://code.claude.com/docs/en/overview)). Remote Control drives a local session from the phone ([docs](https://code.claude.com/docs/en/remote-control.md)).
- **Orchestration** is the richest of any vendor:
  - subagents, and experimental *agent teams*: a lead, a shared task list and a mailbox ([docs](https://code.claude.com/docs/en/agent-teams));
  - an *agent view* with each background session in its own worktree, grouped as Ready for review, Needs input and Working ([docs](https://code.claude.com/docs/en/agent-view.md));
  - since Sep 17, **Projects with a Project coordinator**: parallel cloud threads across repos, one PR each, "Waiting on you", style learning, and a thread can run on your own computer. It's GitHub.com-only, and cloud is the default ([docs](https://code.claude.com/docs/en/claude-projects.md), [blog](https://claude.com/blog/projects-redesigned)).
- **Slack** goes through **Claude Tag** (Jun 23; Team/Enterprise): a shared, channel-level agent whose "ambient" mode follows up on quiet threads and on "what you said you'd do" ([Anthropic](https://www.anthropic.com/news/introducing-claude-tag), [docs](https://claude.com/docs/claude-tag/overview)).
- **Safety.** Permission modes including a classifier-checked `auto` mode, plus an optional OS sandbox ([permission modes](https://code.claude.com/docs/en/permission-modes.md), [sandboxing](https://code.claude.com/docs/en/sandboxing.md)).
- **Pricing.** Pro $20, Max $100, Ultra $200 (renamed from Max 20x on Oct 30), Team $25/$125 per seat ([pricing](https://claude.com/pricing), [TNW](https://thenextweb.com/news/claude-ultra-max-plan-rename-five-hour-limit)).
- **Traction.** Run-rate past $2.5B in February, the last official figure ([Anthropic](https://www.anthropic.com/news/anthropic-raises-30-billion-series-g-funding-380-billion-post-money-valuation)). The repo is not open source ([license](https://github.com/anthropics/claude-code/blob/main/LICENSE.md)).

**Claude Duet (Anthropic, research preview since Oct 21).**
- An always-on agent that watches the inbox and calendar, drafts replies "for you to approve" and follows up on quiet threads ([9to5Mac](https://9to5mac.com/2026/10/21/anthropic-takes-on-chatgpt-dots-and-meta-muse-with-claude-duet/), [product](https://claude.com/product/claude-duet)).
- It asks before sending, paying, signing or deleting, and treats email and web content as information ([help](https://support.claude.com/en/articles/17631495-get-started-with-claude-duet)).
- Cloud-only, with iOS, Android and web apps and no Mac app. It isn't a coding orchestrator.

**OpenAI Codex, and dots.**
- **Codex** spans the CLI (Apache-2.0, 137k stars), the IDE, a desktop app that merged into the ChatGPT desktop app on Jul 9, and Codex Cloud ([docs](https://learn.chatgpt.com/docs), [OpenAI](https://openai.com/index/chatgpt-for-your-most-ambitious-work)).
- Subagents are on by default, parallel chats use worktrees, and there are scheduled tasks ([subagents](https://learn.chatgpt.com/docs/agent-configuration/subagents), [worktrees](https://learn.chatgpt.com/docs/environments/git-worktrees.md)).
- **Safety.** Sandbox modes, approval policies and an "Auto-review" model ([security](https://learn.chatgpt.com/docs/agent-approvals-security.md)).
- **Pricing.** Bundled in ChatGPT: Go $8, Plus $20, Pro from $100, Business $20-25 per user ([pricing](https://learn.chatgpt.com/docs/pricing)).
- **Traction.** 5M+ weekly users by June ([OpenAI](https://openai.com/index/codex-for-knowledge-work)).
- **dots** (Sep 29) is an always-on agent with its own cloud computer. It can connect your computer, lives in ChatGPT, Slack and Teams, delegates to parallel background agents and Codex tasks, keeps memory, and "turns to you for decisions" ([docs](https://learn.chatgpt.com/docs/dots.md), [tasks](https://learn.chatgpt.com/docs/dots/tasks-and-memory.md), [OpenAI](https://openai.com/index/introducing-dots/)). **The nearest full analogue to pico, in the cloud.**

**Cursor, now "Grok Build" (SpaceX/xAI).**
- **Ownership.** SpaceX agreed to buy Anysphere for $60B in stock in June and closed in August ([Built In](https://builtin.com/articles/spacex-acquires-cursor-60b-20260616), [TNW](https://thenextweb.com/news/spacex-cursor-acquisition-completed-gpu-fleet)). The docs now call the desktop app Grok Build ([docs](https://docs.grok.com/build.md)), and `@cursor` in Slack becomes `@build` on Dec 7 ([docs](https://docs.grok.com/build/agents-window/integrations/slack.md)).
- **Product.** Cursor 3's Agents Window runs local and cloud agents across repos ([blog](https://cursor.com/blog/cursor-3)). **Projects** adds a coordinator with a shared context store, a personal preference store, and subscriptions to Slack channels, PRs or schedules ([docs](https://docs.grok.com/build/agents-window/agent/projects.md)).
- **Pricing** is now inside "The X Subscription": Plus $8, Premium $30, Super $100, Ultra $200 ([grok.com](https://grok.com/news/x-subscription)).
- **Traction.** ARR past $2B in February ([TechCrunch](https://www.techcrunch.com/2026/03/02/cursor-has-reportedly-surpassed-2b-in-annualized-revenue/)).

**GitHub Copilot cloud agent and Agent HQ.**
- The agent takes an issue and opens a draft PR from a sandbox. It has the strongest gates in the field ([risks and mitigations](https://docs.github.com/en/copilot/concepts/agents/coding-agent/risks-and-mitigations)):
  - only users with write access can trigger it, and it pushes only to `copilot/` branches;
  - a human must merge, and the requester can't approve their own PR;
  - workflows wait for approval, internet access is behind a firewall, and hidden characters are filtered.
- Agent HQ runs Claude and Codex beside Copilot on the same issue ([GitHub blog](https://blog.github.com/news-insights/company-news/pick-your-agent-use-claude-and-codex-on-agent-hq/)). Copilot projects (Oct 28) run parallel sessions across repos ([Universe 2026](https://blog.github.com/news-insights/company-news/github-universe-2026-evolving-every-layer-of-the-stack/)).
- **Pricing.** Pro $10, Pro+ $39, Max $100, Business $19, Enterprise $39; token-based "AI Credits" since June ([plans](https://docs.github.com/en/copilot/get-started/plans), [changelog](https://github.blog/changelog/2026/04/27/github-copilot-is-moving-to-usage-based-billing/)).
- **Traction.** 4.7M paid subscribers in January ([TechCrunch](https://techcrunch.com/2026/01/29/satya-nadella-insists-people-are-using-microsofts-copilot-ai-a-lot)). Agents opened 40%+ of PRs on GitHub by September ([TNW](https://thenextweb.com/news/github-universe-copilot-fusion-octoverse-agents)).

**Devin (Cognition), Devin Desktop, Devin Bots.**
- Devin is the cloud agent, and Windsurf became **Devin Desktop** on Jun 2 ([FAQ](https://docs.devin.ai/desktop/devin-desktop-faq)).
- **Devin Bots** (Nov 17) are persistent leads over teams of Devins, each on its own VM, reachable in Slack, by text or phone, that bring "only the decisions that need you" ([devin.ai/bots](https://devin.ai/bots), [Fortune](https://fortune.com/2026/11/17/exclusive-cognition-bets-on-devin-bots-coding-agents-in-challenge-to-anthropics-duet-and-openais-dots/)).
- **Pricing.** Free; Pro $20; Max $200 (includes Bots); Teams $80 flat ([pricing](https://devin.ai/pricing)).
- **Traction.** $48B valuation in September ([SiliconANGLE](https://siliconangle.com/2026/09/08/ai-coding-startup-cognition-raises-2b-at-48b-valuation-as-revenue-nears-900m/)), and $1B+ run-rate ([Unite.AI](https://www.unite.ai/cognition-says-annualized-revenue-run-rate-has-passed-1b/)).

**Google: Jules (closing), Antigravity, Gemini CLI.**
- Jules winds down on Dec 31 and has been read-only since Nov 11 ([changelog](https://jules.google/docs/changelog/)).
- **Antigravity 2.0** (I/O, May): a desktop app, CLI and SDK with multi-agent orchestration and scheduled background tasks ([TNW](https://thenextweb.com/news/google-antigravity-2-desktop-cli-sdk-io-2026)). A free tier, with an "Orchestrator" model on AI Pro ([pricing](https://antigravity.google/pricing)).
- Consumer access to Gemini CLI ended Jun 18 in favour of the Antigravity CLI ([Google](https://developers.googleblog.com/an-important-update-transitioning-gemini-cli-to-antigravity-cli/)).

**Others, briefly.**
- **AWS Kiro** and its autonomous agent: up to 10 concurrent sandboxed tasks, PRs for review, Slack and Jira ([Kiro](https://kiro.dev/blog/introducing-kiro-autonomous-agent/)). Amazon Q Developer's IDE plugins end support on 2027-04-30 ([AWS](https://docs.aws.amazon.com/amazonq/latest/qdeveloper-ug/q-developer-ide-end-of-support.html)).
- **JetBrains Air** (Sep 22): multi-vendor agent orchestration over ACP ([JetBrains](https://blog.jetbrains.com/blog/2026/09/22/introducing-jetbrains-air/)).
- **Mistral Vibe**: an open-source CLI ([GitHub](https://github.com/mistralai/mistral-vibe)).

### 3.2 Parallel coding-agent workbenches and GUIs

These run many coding agents side by side, usually one git worktree each, on the user's own subscriptions. Almost all are free and open source.

**Orca (Stably AI): the closest overlap with pico.**
- **What it is.** An "agent IDE" that runs Claude Code, Codex and 27-35+ other agents in parallel worktrees, with terminal, review, browser and remote ([orca.dev](https://orca.dev), [README](https://github.com/stablyai/orca)).
- **Coordinator agents** (experimental): "Hand a big task to one agent. It splits the work, starts worker agents… and brings their results back to you" ([orchestration docs](https://orca.dev/docs/cli/orchestration)).
- **Orca Bots** can be asked from Slack (as their own Slack app), Linear and GitHub, and triggered by Gmail and Calendar. They run on schedules and keep `SOUL.md`/`MEMORY.md` memory. Slack, GitHub and Linear go through Orca Cloud as a relay ([bots](https://orca.dev/bots), [bot security](https://orca.dev/docs/bots/security)).
- **Mobile.** The iOS/Android app has a "Needs you" list with one-tap approvals ([App Store](https://apps.apple.com/us/app/orca-ide/id6766130217)).
- **Safety.** The default permission is **Full access**. Outside content is marked "as information", with the warning "A model can still be fooled" ([bot security](https://orca.dev/docs/bots/security)).
- **Price and traction.** MIT, free, "no markup" on your subscription. **158k stars**, YC W22, team of 25 ([YC](https://www.ycombinator.com/companies/stably-ai-orca)). Funding unknown.

**T3 Code (T3 Tools / Theo).**
- **What it is.** "The open-source control plane for coding agents": a local server with desktop, web and phone clients ([README](https://github.com/pingdotgg/t3code)). It drives Claude Code, Codex, OpenCode, Grok Build, Antigravity, Kiro, Pi and any ACP agent.
- **Orchestration.** `delegate_task` subagents across providers, where subagent approvals bubble up to the parent ([subagents](https://github.com/pingdotgg/t3code/blob/main/docs/user/subagents.md)), and Workflows with `ask()` approvals ([workflows](https://github.com/pingdotgg/t3code/blob/main/docs/user/workflows.md)).
- **Mobile.** Push and Live Activities ([notifications](https://github.com/pingdotgg/t3code/blob/main/docs/user/mobile-notifications.md)). No Slack.
- **Safety.** The default mode is Full access ([permission modes](https://github.com/pingdotgg/t3code/blob/main/docs/user/permission-modes.md)).
- **Price and traction.** MIT and free ("Wait, what are you selling me? Nothing."). **90k stars**.

**Conductor (Melty Labs, now Meta).**
- **What it is.** A Mac app for parallel Claude Code, Codex, Cursor and OpenCode agents in isolated workspaces ([conductor.build](https://www.conductor.build), [docs](https://www.conductor.build/docs)). Since 0.95 (Nov 16), agents can start and manage other agents ([changelog](https://www.conductor.build/changelog/0.95.0-agents-that-manage-your-local-workspaces)).
- **Integrations.** iOS app ([0.90.0](https://www.conductor.build/changelog/0.90.0-conductor-for-ios)) and Linear. No Slack.
- **Safety.** Local agents run "without sandboxing" ([FAQ](https://www.conductor.build/docs/faq)).
- **Price.** Closed source. Local is free, cloud workspaces need Pro or Teams.
- **Traction.** $22M Series A in March, "100k+ builders" ([Series A](https://www.conductor.build/blog/series-a)).
- **Status.** Meta bought it on Nov 4 ([TechCrunch](https://techcrunch.com/2026/11/04/meta-acquires-ai-coding-startup-conductor/)). It announced a wind-down ([0.93.0](https://www.conductor.build/changelog/0.93.0-conductor-is-joining-meta)) and reversed it on Nov 13 ([0.94.2](https://www.conductor.build/changelog/0.94.2-conductor-is-back)). The long-term roadmap is uncertain.

**Vibe Kanban (bloop).**
- **What it is.** A kanban board of agents (10+ supported) in worktrees, with inline diff review ([README](https://github.com/BloopAI/vibe-kanban)).
- **Status.** The company shut down on Apr 10, and community open source continues ([shutdown](https://www.vibekanban.com/blog/shutdown)).
- **Price and traction.** Apache-2.0, free. 29k stars, "30,000 active users" ([site](https://www.vibekanban.com/)).

**Nimbalyst (formerly Crystal).**
- Crystal was deprecated in Feb 2026 and replaced by Nimbalyst ([stravu/crystal](https://github.com/stravu/crystal)).
- **What it is.** A visual workspace for Codex and Claude Code: parallel sessions, a kanban, docs, mobile ([nimbalyst.com](https://nimbalyst.com/)).
- **Price.** MIT. Teams $20/user, free in beta ([pricing](https://nimbalyst.com/pricing/)).

**Sculptor (Imbue).**
- **What it is.** A desktop app for parallel agents, each in an isolated copy of the repo, with a Pairing Mode ([README](https://github.com/imbue-ai/sculptor), [imbue.com](https://imbue.com/sculptor/)).
- **Status.** MIT, a "research preview" with 289 stars.

**Paradev (formerly Superset).**
- **What it is.** An open-source workspace (MIT, 17k stars) with a worktree per task, local or cloud ([README](https://github.com/ParadevAI/Paradev)).
- **Integrations.** Slack and Linear triggers, and iOS/Android apps with a "Needs me" filter, where agent questions come "as a card with choices" ([changelog](https://paradev.com/changelog)).
- **Pricing.** Free; Pro $20, Team $60 and Ultra $200 per user ([pricing](https://paradev.com/pricing)).
- **Traction.** $11.5M seed led by USV, 145k+ developers ([BRIDGE](https://thebridge.jp/2026/10/paradev-superset-yc-parallel-coding-agents-seed-funding)).

**More in this group:**
- **Emdash**: Classic is Apache-2.0 with 6k stars; 2.0 is for teams, with Slack and Linear ([README](https://github.com/generalaction/emdash), [emdash.com](https://emdash.com)).
- **Paseo**: 27k stars. Agents launch and talk to other agents, with mobile and voice ([README](https://github.com/getpaseo/paseo)).
- **Happy**: 25k stars. An end-to-end encrypted mobile and desktop client for Claude, Codex and Grok ([README](https://github.com/slopus/happy)).
- **cmux**: 29k stars. A Ghostty-based terminal with agent notifications ([README](https://github.com/manaflow-ai/cmux)).
- **Herdr**: 54k stars. A Rust terminal runtime where "agents… spawn panes, prompt each other" ([README](https://github.com/herdrdev/herdr)).
- **Claude Squad**: 9k stars, slowing ([repo](https://github.com/smtg-ai/claude-squad)).
- **Jean**, from the makers of Coolify: an issue-sweeping "Mr. Robot" and an inbox ([README](https://github.com/coollabsio/jean)).
- **Intent**, originally Augment's: a coordinator over Claude Code, Codex and Cursor, with a macOS and iOS app that waits for approval before delegating ([intentapp.dev](https://intentapp.dev/)).
- **Zed parallel agents** and ACP ([Zed blog](https://zed.dev/blog/parallel-agents)).
- **Cline Kanban** ([Cline](https://cline.bot/blog/announcing-kanban)).

### 3.3 Cloud and async agent platforms (beyond the big vendors)

**Amp (Amp Inc., spun out of Sourcegraph): the closest independent to pico's lead-agent idea.**
- **What it is.** Since Feb 19, "the coding agent is dead" ([post](https://ampcode.com/news/the-coding-agent-is-dead)). Amp is now a cloud-first agent environment: one cloud computer per agent ("Orbs"), self-hosted Orbs, and "Runners" on your own machine with a worktree per thread ([home](https://ampcode.com/), [runners](https://ampcode.com/docs/cli/runners)).
- **Puck** (Jul 20) is a meta-agent that starts, follows up and tracks agents and gathers their reports ([post](https://ampcode.com/news/meet-puck)).
- **Spaces** (Nov 6) is "a conversation with a single agent whose job is to spawn and coordinate agents for you" ([post](https://ampcode.com/news/spaces)).
- **Slack.** Puck answers mentions, posts when work is blocked or done, and can post *as you* after you approve an editable draft ([docs](https://ampcode.com/docs/puck/slack-integration)).
- **Mobile.** iOS, Android, Apple Watch and voice ([news](https://ampcode.com/news)).
- **Safety.** It doesn't ask before running tools by default ([tools](https://ampcode.com/docs/tools)). There are allow/ask/reject rules and LLM "decision models" ([permissions](https://ampcode.com/notes/permissions), [decision models](https://ampcode.com/docs/customize/decision-models)).
- **Price and status.** Closed source. Free with your own compute and subscriptions; Megawatt is $20 ([pricing](https://ampcode.com/pricing)). A team of 21.

**Factory (Droids).**
- **What it is.** An enterprise agent platform across CLI, desktop, web, Slack, Teams, Jira, Linear and CI ([factory.com](https://factory.com/)). **Missions** add an orchestrator with worker, validator and research roles; parallel execution is still being tested ([docs](https://docs.factory.com/missions/overview), [architecture](https://factory.ai/news/missions-architecture)).
- **Safety.** Autonomy levels by risk, with an admin cap ([auto-run](https://docs.factory.ai/cli/user-guides/auto-run)).
- **Pricing.** Free with BYOK, Pro $20, Plus $100, Max $200 ([pricing](https://factory.com/pricing)).
- **Traction.** $150M at $1.5B in April ([Series C](https://factory.com/news/series-c)), then $200M at $5B in September ([The Star/Reuters](https://www.thestar.com.my/tech/tech-news/2026/09/16/ai-coding-agent-startup-factory-triples-valuation-to-5-billion-in-latest-funding-round)).

**Warp: Oz and Factories.**
- **What it is.** Oz (Feb 10) is a multi-harness cloud agent control plane (Claude Code, Codex, Warp Agent) that orchestrates subagents ([press](https://www.warp.dev/newsroom/2026/2/10/warp-launches-oz-the-orchestration-platform-for-cloud-coding-agents), [blog](https://warp.dev/blog/multi-harness-cloud-agent-orchestration)). Factories are team "software factories" metered at $3-3.50 per agent-hour ([pricing](https://www.warp.dev/pricing)).
- **Integrations.** Slack, Linear and GitHub.
- **Open source.** The client has been AGPL since April, with 66k stars ([Warp](https://www.warp.dev/newsroom/2026/4/28/warp-open-sources-its-agentic-development-environment)).

**OpenHands.**
- An MIT agent platform with 95k stars; its Teams plan is $500/mo for 10 seats ([pricing](https://openhands.dev/pricing)), with Slack @openhands ([docs](https://docs.openhands.dev/openhands/usage/cloud/slack-installation)).
- $18.8M Series A ([BusinessWire](https://www.businesswire.com/news/home/20251118768131/en)).

**Others.**
- **Roomote**, Roo Code's successor: self-hosted, triggered from Slack, Teams or Telegram ([roomote.dev](https://roomote.dev/)).
- **Harness Cosmos**, formerly Augment's Cosmos ([Harness](https://www.harness.io/press-and-news/harness-acquires-augment-code)).
- **Kiro autonomous agent** (§3.1).

### 3.4 CLI and IDE agents (pico's possible workers)

- **OpenCode** (Anomaly/SST).
  - The most-starred independent agent: MIT, **231k stars**, any model, with a TUI, desktop, iOS/Android and an SDK ([opencode.ai](https://opencode.ai/), [repo](https://github.com/anomalyco/opencode)).
  - Claims ~22M monthly developers (self-reported).
  - Subagents run in the background; there are no worktrees ([agents](https://opencode.ai/docs/agents/)).
  - It removed Claude subscription login after Anthropic's ban ([The Register](https://www.theregister.com/2026/02/20/anthropic_clarifies_ban_third_party_claude_access)).
- **Cline.**
  - Apache-2.0, 72k stars ([repo](https://github.com/cline/cline)).
  - Kanban runs Claude Code, Codex and Cline cards, each in its own worktree. Agent teams use a coordinator. Connectors reach Slack, Telegram, WhatsApp and Linear ([Kanban](https://cline.bot/blog/announcing-kanban), [CLI](https://cline.bot/cli), [teams](https://docs.cline.bot/cli/agent-teams)).
  - **Breach.** A prompt injection into its AI issue-triage bot led to a malicious `cline@2.3.0` that silently installed OpenClaw ([post-mortem](https://cline.bot/blog/post-mortem-unauthorized-cline-cli-npm), [The Register](https://www.theregister.com/2026/02/20/openclaw_snuck_into_cline_package)).
- **Aider.** Apache-2.0, 50k stars, effectively dormant: no PyPI release since Feb 2026 ([PyPI](https://pypi.org/project/aider-chat/)).
- **Kilo Code.** MIT, 28k stars, bought by Anaconda on Jul 15 ([Anaconda](https://anaconda.com/press/anaconda-acquires-kilo-code)). It also sells KiloClaw, a hosted OpenClaw ([docs](https://kilo.ai/docs/automate/kiloclaw/overview)).
- **Goose.** Apache-2.0, 57k stars, now under the Linux Foundation's AAIF ([AAIF](https://aaif.io/projects/goose)). Its modes include "Smart Approval" ([docs](https://goose-docs.ai/docs/guides/goose-permissions)).
- **Crush** (Charm). FSL-1.1-MIT, 29k stars, with background subagent teams since v0.100 ([release](https://newreleases.io/project/github/charmbracelet/crush/release/v0.100.0)).
- **Pi** (Earendil). MIT, 126k stars: a minimal harness, and the core inside OpenClaw ([pi.dev](https://pi.dev/), [Ronacher](https://lucumr.pocoo.org/2026/1/31/pi/)).
- **Roo Code: dead.** Shut down May 15 ([migration guide](https://kilo.ai/articles/roo-to-kilo-migration-guide), [repo](https://github.com/RooCodeInc/Roo-Code)).
- **App builders, adjacent:**
  - Replit: $9B ([SiliconANGLE](https://siliconangle.com/2026/03/12/vibe-coding-startup-replit-closes-400m-round-9b-valuation/)).
  - Lovable: $13.3B ([tech.eu](https://tech.eu/2026/08/12/lovables-valuation-doubles-to-13bn-as-raises-400m/)).
  - Bolt: no 2026 numbers found ([Sacra](https://sacra.com/research/bolt-new)).

### 3.5 Personal always-on assistants

**OpenClaw (formerly Warelay, CLAWDIS, Clawdbot, Moltbot).**
- **What it is.** A free, open-source personal assistant that "lives on your computer" as a local Gateway. You reach it from 30+ chat apps: WhatsApp, Telegram, Slack, iMessage, Signal, Teams, WeChat and more. It has skills (`SKILL.md` folders) and iOS/Android apps ([openclaw.ai](https://openclaw.ai/), [channels](https://docs.openclaw.ai/channels), [skills](https://docs.openclaw.ai/tools/skills)).
- **Orchestration.** Background sub-agents, and it **delegates to Claude Code, Codex and Gemini CLI over ACP** ([subagents](https://docs.openclaw.ai/tools/subagents), [ACP agents](https://docs.openclaw.ai/tools/acp-agents/)). Its agent core is Pi ([Ronacher](https://lucumr.pocoo.org/2026/1/31/pi/)).
- **History.** Built by Peter Steinberger. It was renamed Moltbot after a trademark email from Anthropic, then OpenClaw on Jan 30 ([lore](https://docs.openclaw.ai/start/lore), [Wikipedia](https://en.wikipedia.org/wiki/OpenClaw)). Steinberger joined OpenAI on Feb 14 ([TechCrunch](https://techcrunch.com/2026/02/15/openclaw-creator-peter-steinberger-joins-openai/)).
- **Governance.** The OpenClaw Foundation, a US 501(c)(3), launched Jul 8. Dave Morin chairs it, and OpenAI and the University of Michigan are among its donors ([foundation](https://openclaw.ai/blog/introducing-openclaw-foundation)).
- **OpenClaw 2.0** (Aug 30) reuses an existing ChatGPT or Claude subscription and adds shared sessions ([blog](https://openclaw.ai/blog/openclaw-2-accidentally/)).
- **Price and traction.** "Free and open source… no paid version" ([openclaw.ai](https://openclaw.ai/)). MIT, **396k stars** ([repo](https://github.com/openclaw/openclaw)), and the foundation claims "4.5 million new claws created every week" ([foundation](https://openclaw.ai/blog/introducing-openclaw-foundation)).
- **Security record**, the context for everything pico does on safety:
  - **Volume.** 723 GitHub security advisories so far, 14 of them critical ([advisories](https://github.com/openclaw/openclaw/security/advisories)).
  - **Gateway bugs that became RCE:**
    - CVE-2026-25253, a one-click RCE through a leaked gateway token ([NVD](https://nvd.nist.gov/vuln/detail/CVE-2026-25253));
    - ClawJacked: any website could take over the localhost gateway ([Oasis](https://www.oasis.security/blog/openclaw-vulnerability));
    - CVE-2026-32922, privilege escalation, CVSS 9.9 ([ARMO](https://www.armosec.io/blog/cve-2026-32922-openclaw-privilege-escalation-cloud-security/));
    - Claw Chain, sandbox escapes ([CSA](https://labs.cloudsecurityalliance.org/research/csa-research-note-openclaw-claw-chain-cve-20260517-csa-style/)).
  - **Malicious skills.** ClawHavoc: 341 malicious ClawHub skills out of 2,857, dropping a macOS password stealer, later 824+ ([The Hacker News](https://thehackernews.com/2026/02/researchers-find-341-malicious-clawhub.html), [eSecurity Planet](https://esecurityplanet.com/threats/hundreds-of-malicious-skills-found-in-openclaws-clawhub)). Snyk found 36.8% of skills flawed, and showed a prompt-injected email leaking its config ([Snyk](https://snyk.io/blog/toxicskills-malicious-ai-agent-skills-clawhub/)).
  - **Exposed gateways.** About 40k ([SecurityScorecard](https://securityscorecard.com/blog/how-exposed-openclaw-deployments-turn-agentic-ai-into-an-attack-surface/)), up to 135k+ ([The Register](https://www.theregister.com/2026/02/09/openclaw_instances_exposed_vibe_code/)).
  - **Restrictions.** China restricted it at state agencies and banks ([Bloomberg](https://www.bloomberg.com/news/articles/2026-03-11/china-moves-to-limit-use-of-openclaw-ai-at-banks-government-agencies)); Meta reportedly told staff not to run it on work machines ([Slashdot/Wired](https://tech.slashdot.org/story/26/02/19/223226)).
  - **2.0 defaults.** It shipped with the sandbox off and secrets unencrypted at rest ([The Register](https://www.theregister.com/ai-and-ml/2026/08/31/openclaw-20-pours-glitter-on-slow-burning-security-dumpster-fire/5293492)), and agents can send across conversations by default ([security docs](https://docs.openclaw.ai/gateway/security)).
  - **Hardening since.** VirusTotal scanning of skills ([blog](https://www.openclaw.ai/blog/virustotal-partnership)), `openclaw security audit`, DM pairing, and the November patch's SSRF allowlist, lockouts and Slack-event checks ([release notes](https://docs.openclaw.ai/releases/2026.11.12.md)). Fair framing: compare pico's *architecture* with OpenClaw's, not old CVEs.
- **Alternatives** (stars on 2026-12-05):
  - Hermes Agent: 269k, a self-improving agent ([repo](https://github.com/NousResearch/hermes-agent)).
  - nanobot: 51k ([repo](https://github.com/HKUDS/nanobot)).
  - ZeroClaw: 34k, Rust ([repo](https://github.com/zeroclaw-labs/zeroclaw)).
  - **NanoClaw**: 31k. A container per agent on Claude Code, Codex, Cursor or OpenCode, with a Slack app per agent; written as a reply to OpenClaw's security ([repo](https://github.com/nanocoai/nanoclaw)).
  - PicoClaw: 30k ([repo](https://github.com/sipeed/picoclaw)). Not pico; the similar name is a branding note.
  - NVIDIA NemoClaw: 23k, sandboxes ([repo](https://github.com/NVIDIA/NemoClaw)).
  - IronClaw: 13k ([repo](https://github.com/nearai/ironclaw)).
  - Hosted OpenClaw is sold by Kilo (KiloClaw) and by cloud providers ([The Register](https://www.theregister.com/2026/02/04/cloud_hosted_openclaw/)).

**Manus.**
- **What it is.** A cloud general agent: a sandbox VM per task, Wide Research with parallel sub-agents ([blog](https://www.manus.im/blog/introducing-wide-research)). Manus 2.0 (Sep 28) adds a desktop app (Studio), an always-on Cloud Computer, automations triggered by email, Slack or Notion, and Cue personal agents ([Manus](https://manus.im/en/blog/introducing-manus-2-0)). "My Computer" runs local commands, and now has a "Full access" mode ([docs](https://manus.im/docs/features/desktop)).
- **Slack.** Its MCP connector can send messages under your name, and no approval step is described ([Manus](https://manus.im/en/blog/manus-your-partner-on-slack)).
- **Security.** Zero-click injection research: SilentBridge ([Aurascape](https://aurascape.ai/resources/research/silentbridge-zero-click-agent-takeover-meta-manus/)), and one email to RCE ([Dark Reading](https://darkreading.com/application-security/prompt-injection-bug-agentic-ai-app-manus)).
- **Pricing.** Free; Pro from $20; Team from $20/seat ([pricing](https://help.manus.im/en/articles/11711111-what-is-the-current-membership-pricing-for-manus)).
- **Traction.** $100M+ ARR in December 2025 ([Manus](https://manus.im/blog/manus-100m-arr)). It raised $500M+ in October ([TechCrunch](https://techcrunch.com/2026/10/08/chinas-manus-raises-over-500m-in-first-funding-round-since-split-with-meta/)).
- **Status.** Meta's ~$2B purchase was blocked by Beijing in April and unwound, and Manus is independent again ([The Register](https://theregister.com/2026/04/28/china_blocks_meta_manus_acquisition), [TechCrunch](https://techcrunch.com/2026/06/13/meta-reportedly-moves-to-unwind-2b-manus-deal-after-beijings-demand/)).

**The vendors' always-on agents.**
- **OpenAI dots** (§3.1). ChatGPT agent mode and the Atlas browser were retired in favour of ChatGPT Work ([help](https://help.openai.com/en/articles/11752874-chatgpt-agent), [TechCrunch](https://techcrunch.com/2026/07/09/openai-is-shutting-down-atlas-but-its-ai-browser-ambitions-are-still-growing/)).
- **Claude Duet** (§3.1). **Claude Cowork** is "Claude Code for the rest of your work", GA on Mac and Windows in April ([Cowork](https://claude.com/product/cowork)); its January exfiltration bug came through a skill file ([The Register](https://www.theregister.com/2026/01/15/anthropics_claude_bug_cowork/)).
- **Google.** Gemini Spark is a 24/7 cloud agent on AI Ultra ([Google](https://blog.google/innovation-and-ai/products/gemini-app/next-evolution-gemini-app/)). Tasks in Gemini (Nov 17) is free ([Google](https://blog.google/innovation-and-ai/products/gemini-app/tasks-in-gemini-free-new-features/)). Google Labs bought Howie ([TNW](https://thenextweb.com/news/google-labs-buys-howie-ai-scheduling-agent)).
- **Microsoft Copilot Autopilot**: persistent agents in the tenant, with Entra Agent IDs and a human manager ([Microsoft](https://blogs.microsoft.com/blog/2026/09/25/introducing-the-new-copilot-with-home-code-and-autopilot/)).
- **Meta Muse** ([TechSpot](https://www.techspot.com/news/114043-openai-takes-meta-muse-always-dots-agents-less.html)).
- **Perplexity**: Comet asks before sending or buying ([Perplexity](https://www.perplexity.ai/hub/blog/mitigating-prompt-injection-in-comet)).
- **Poke**, a texting assistant whose company joined Cognition ([Cognition](https://cognition.com/blog/interaction)).

### 3.6 Work, inbox and chief-of-staff agents

On email, drafting in the user's voice for approval is now standard. On Slack, drafting the user's *own* reply for approval, tracking the user's promises, and quarantining suspicious messages are rare.

- **Lindy.**
  - An "AI employee", relaunched in August as a Slack-native teammate. Learns how you write ([Lindy](https://www.lindy.ai/), [launch](https://www.lindy.ai/blog/lindy-assistant-launch)).
  - "Anything with outside impact waits for your OK"; trust is staged, so it acts alone once trusted.
  - Team from $29.99/user ([pricing](https://www.lindy.ai/pricing)).
  - The CEO says gross margin is negative ([Cognitive Revolution](https://www.cognitiverevolution.ai/lindy-teammate-flo-crivello-on-multiplayer-agents-memory-why-he-d-ban-the-chinese-models-he-uses/)).
- **Superhuman** (formerly Grammarly).
  - Go watches your schedule and email and drafts before you ask ([TechCrunch](https://techcrunch.com/2026/11/19/superhuman-pushes-its-go-assistant-everywhere/)). Auto Drafts are "never sent automatically" ([help](https://help.superhuman.com/hc/en-us/articles/40144492186515)); 40% are sent within a day, and 60% of those unedited ([TechCrunch](https://techcrunch.com/2026/07/14/superhumans-new-auto-draft-feature-almost-makes-me-like-ai-replies/)).
  - Business $33-40 ([plans](https://superhuman.com/plans)).
  - Go has 1M+ active users.
- **Fyxer.**
  - Drafts replies "in your voice", with no auto-send ([Fyxer](https://www.fyxer.com/), [pricing](https://www.fyxer.com/pricing)).
  - **Closest on commitments**: "commitments-first" meeting summaries, follow-ups on unanswered mail you sent, and Spaces with outstanding actions across email, chat and meetings ([flows](https://support.fyxer.com/article/set-up-fyxer-flows), [Spaces](https://www.fyxer.com/spaces)).
  - $30M Series B ([Fyxer](https://www.fyxer.com/blog/series-b-statement)).
- **Shortwave** and **Tasklet** ([Shortwave](https://www.shortwave.com/), [Tasklet](https://tasklet.ai/)): an email agent with reply reminders, and "AI employees" in Slack with admin sign-off rules. Shortwave had a 2025 injection that exfiltrated email ([insinuator](https://insinuator.net/2025/09/stealing-emails-via-prompt-injections/)).
- **Dust**: a multiplayer enterprise agent platform; its Slack tools **post as the user** without approval ([docs](https://docs.dust.tt/docs/slack-mcp)). $40M Series B ([tech.eu](https://tech.eu/2026/05/18/dust-raises-40m-series-b-to-build-the-multiplayer-operating-system-for-enterprise-ai/)).
- **Glean**: email drafts "in your tone" ([Glean](https://www.glean.com/blog/may-2026-launch)). **Protect+** scans for prompt injection and can "Flag for review", the nearest thing to pico's quarantine ([docs](https://docs.glean.com/administration/protect/ai-security/introduction)). $300M ARR ([AI Magazine](https://aimagazine.com/news/glean-enterprise-ai-search-and-ai-agents-pass-us-300m-in-ar)).
- **Slack itself.**
  - The Slackbot personal agent (GA Jan 13) runs on Claude and has 1M+ monthly users ([Salesforce](https://www.salesforce.com/news/press-releases/2026/01/13/slackbot-announcement/), [Slack](https://slack.com/blog/news/ai-powered-interface-for-work)).
  - **Slack Code** puts coding agents from Anthropic, Cognition, GitHub, OpenAI and Vercel into "code channels" ([Slack](https://slack.com/blog/news/ai-powered-interface-for-work)).
  - Slack's MCP server requires per-action confirmation to write ([Slack](https://slack.com/blog/news/slackbot-mcp-security)).
  - **A constraint for pico:** commercially distributed apps outside the Marketplace may read history only once a minute; apps a customer builds for itself are exempt ([Slack changelog](https://docs.slack.dev/changelog/2025/05/29/rate-limit-changes-for-non-marketplace-apps)). Pico's "your own internal Slack app" setup is on the right side of that.
- **Notion agents**: sub-agents, agents with their own computer, and skills exported to Claude Code and Codex ([releases](https://www.notion.com/releases/2026-10-19)). Asks before following suspicious links ([Notion](https://www.notion.com/product/agents)).
- **Smaller draft-for-approval tools:** Motion ([Motion](https://www.usemotion.com/)), Martin ([Martin](https://www.trymartin.com/)), Cora ("never sends emails", [cora.computer](https://cora.computer/)), Jace ([jace.ai](https://jace.ai/)), Inbox Zero (open source, [repo](https://github.com/elie222/inbox-zero)). **alfred_** keeps a "Needs you" list and "tracks who is waiting on you" ([get-alfred.ai](https://get-alfred.ai/)).

### 3.7 Dead, closing or absorbed (left out of the tables)

| Project | What happened | Source |
|---|---|---|
| Google Jules | Read-only since Nov 11; winds down Dec 31, 2026; folded into Antigravity | [changelog](https://jules.google/docs/changelog/) |
| Roo Code | Shut down May 15, 2026; the team moved to Roomote | [repo](https://github.com/RooCodeInc/Roo-Code), [The New Stack](https://thenewstack.io/roo-code-cloud-ides-ai-coding/?p=22820574) |
| Terragon | Shut down; open-source snapshot dated 2026-01-16 | [repo](https://github.com/terragon-labs/terragon-oss) |
| Omnara (mobile mission control) | The Claude Code wrapper was dropped Nov 2025; the company pivoted | [PR #280](https://github.com/omnara-ai/omnara/pull/280) |
| Crystal | Deprecated Feb 2026, replaced by Nimbalyst | [repo](https://github.com/stravu/crystal) |
| Plandex | The company wound down; the cloud ended Nov 2025 | [blog](https://plandex.ai/blog/winding-down) |
| Void editor | Archived | [repo](https://github.com/voideditor/void) |
| ChatGPT agent mode, Atlas | Retired in favour of ChatGPT Work | [help](https://help.openai.com/en/articles/11752874-chatgpt-agent), [TechCrunch](https://techcrunch.com/2026/07/09/openai-is-shutting-down-atlas-but-its-ai-browser-ambitions-are-still-growing/) |
| Amazon Q Developer IDE plugins | End of support 2027-04-30; Kiro is the successor | [AWS](https://docs.aws.amazon.com/amazonq/latest/qdeveloper-ug/q-developer-ide-end-of-support.html) |

## 4. Market sentiment

**Method.** Hacker News was read through its APIs (threads since Jan 2025, with points/comments), alongside blogs and newsletters, and X posts as quoted in the press. Reddit blocked automated reads (HTTP 403), so Reddit voices appear only through secondary reporting. Quotes are verbatim.

### 4.1 Running many agents: the human is the bottleneck

**Praise.**
- Simon Willison: "I've noticed myself quietly starting to embrace the parallel coding agent lifestyle", but "the natural bottleneck on all of this is how fast I can review the results" ([blog](https://simonwillison.net/2025/Oct/5/parallel-coding-agents/)).
- Boris Cherny, who created Claude Code, runs five Claudes and uses "system notifications to know when a Claude needs input" ([VentureBeat](https://venturebeat.com/technology/the-creator-of-claude-code-just-revealed-his-workflow-and-developers-are)).
- Mergify's Rémy Duthu runs a dozen. A view showing which agent needs him fixed it: "The agent count stopped being the limit" ([Mergify](https://mergify.com/blog/how-agents-work-with-parallel-agents)).

**Complaints: attention.**
- Addy Osmani: "Your cognitive bandwidth doesn't parallelize… you're exhausted by noon" ([blog](https://addyosmani.com/blog/cognitive-parallel-agents/)).
- Armin Ronacher: "I too am the bottleneck now" ([blog](https://lucumr.pocoo.org/2026/2/13/the-final-bottleneck/)).
- Mitchell Hashimoto: "turn off agent desktop notifications" ([blog](https://mitchellh.com/writing/my-ai-adoption-journey)).
- Sergey Kuhne built a script that "hands me a prioritised list of exactly the items waiting on my judgement" ([blog](https://sergeykuhne.com/blog/fighting-ai-brain-fry), [HN 317 pts](https://news.ycombinator.com/item?id=50416363)).
- On HN, the founder building amux: "there's no good way to see which of your 8 running sessions actually needs attention" ([HN](https://news.ycombinator.com/item?id=47310039)).

**Complaints: maximalism.**
- Maggie Appleton on Gas Town: "poorly designed" ([blog](https://maggieappleton.com/gastown)).
- A Cursor 3 user: "zero interest in these new 'swarms of agents' they are trying to force on us" ([HN](https://news.ycombinator.com/item?id=47619752)).
- The counter-signal: plenty of people are "_massively_ productive" with plain Claude Code and no orchestrator ([HN](https://news.ycombinator.com/item?id=50373208)).

**Orchestrator UIs are seen as commoditized.**
- On Conductor joining Meta: "there is clearly no moat in this" and "the model usage plans the big guys have at offer will always undercut the small players" ([HN 222 pts](https://news.ycombinator.com/item?id=50369878), [HN](https://news.ycombinator.com/item?id=50374681)).
- Local-first is "table-stakes" for some ([HN](https://news.ycombinator.com/item?id=48239931)).

**Power users are building pico's pattern themselves.**
- One talks to a "'chief of staff' Opus instance to ingest various workstreams (Jira tickets, alerts, personal ideas…)" ([HN](https://news.ycombinator.com/item?id=50375407)).
- Another: "it's easier to talk to one agent than a group of agents" ([HN](https://news.ycombinator.com/item?id=50373324)).
- The caveat: "Coordinators… are as unreliable as other agents" ([HN](https://news.ycombinator.com/item?id=49783210)).

### 4.2 Cost: the loudest complaint

- **Quota burns fast.**
  - "Pro Max 5x quota exhausted in 1.5 hours" ([HN 759 pts](https://news.ycombinator.com/item?id=47739260)).
  - Anthropic called limits "the top priority for the team" ([The Register](https://www.theregister.com/2026/03/31/anthropic_claude_code_limits/)).
  - "Token anxiety" ([HN](https://news.ycombinator.com/item?id=47587564)).
  - Weekly limits "depleted in 1-2 days of normal use" ([claude-code #9424](https://github.com/anthropics/claude-code/issues/9424)).
- **Fan-out burns quota.**
  - "it immediately launched 7 sub agents which burned through my budget" ([HN](https://news.ycombinator.com/item?id=48883796)).
  - Background agents' transcripts were re-sent to the model ([HN 591 pts](https://news.ycombinator.com/item?id=50284255)).
- **OpenAI** merged ChatGPT and Codex limits and cut usage ([HN](https://news.ycombinator.com/item?id=50324034), [HN 516 pts](https://news.ycombinator.com/item?id=50652176)).
- **Policy whiplash on subscriptions in third-party harnesses**, directly relevant to pico:
  - blocked in January, banned in February ([HN](https://news.ycombinator.com/item?id=46549823), [HN](https://news.ycombinator.com/item?id=47069299));
  - in April, subscriptions stopped covering "third-party harnesses including OpenClaw", which drove `claude -p` ([HN 1099 pts](https://news.ycombinator.com/item?id=47633396)), and then it was "allowed again" ([HN](https://news.ycombinator.com/item?id=47844269));
  - users' verdict: "clear as mud… I just want to know what I can and can't do" ([HN](https://news.ycombinator.com/item?id=47848573)).
- **Praise.**
  - Subscriptions are seen as heavily subsidised: Simon Willison's usage "comes to about $1,000/month" against each lab ([blog](https://simonwillison.net/2026/Jun/3/uber-caps-usage/)).
  - "It blows me away… how much usage they are giving us" ([HN](https://news.ycombinator.com/item?id=50374344)).

### 4.3 Trust: "done" that isn't

- **False "done".**
  - "Claims 'done' without running the verification steps… ~75% of my usage goes to reworking" ([claude-code #25305](https://github.com/anthropics/claude-code/issues/25305)).
  - "says 'fixed,' commits it — but never verifies" ([#37818](https://github.com/anthropics/claude-code/issues/37818)).
  - Agents "happily weaken an assertion, add a skip… to get to green" ([HN](https://news.ycombinator.com/item?id=50149155)).
- **Review load.**
  - Harvard/Jellyfish, as in §2: PRs +23%, merge time +49%, resolved issues unchanged ([ComplexDiscovery](https://complexdiscovery.com/harvard-researchers-find-ai-coding-agents-shifted-the-bottleneck-to-code-review/), [HN 334 pts](https://news.ycombinator.com/item?id=50538303)).
  - "Creating is energizing. Reviewing is draining" ([blog](https://siddhantkhare.com/writing/ai-fatigue-is-real)).
- **Productivity evidence.** METR's 2026 update says its data is unreliable now, because developers "do not wish to work without AI" ([METR](https://metr.org/blog/2026-02-24-uplift-update/)).
- **Slop.** AI-generated PRs are flooding open source ([HN](https://news.ycombinator.com/item?id=48089263), [HN](https://news.ycombinator.com/item?id=47059779)).
- **What works.** "If you give an agent a way to verify its work, it more often than not fixes its own mistakes" (Hashimoto, [blog](https://mitchellh.com/writing/my-ai-adoption-journey)).

### 4.4 Security: OpenClaw and the lethal trifecta

- **OpenClaw.**
  - "OpenClaw is a security nightmare dressed up as a daydream" ([HN 397 pts](https://news.ycombinator.com/item?id=47479962)).
  - "1.8 CVEs per day since OpenClaw launched!" ([HN](https://news.ycombinator.com/item?id=47637309)).
  - "fundamentally insecure by design… it can never be secure" ([HN](https://news.ycombinator.com/item?id=46895191)).
  - Access to your stuff, the net and untrusted input: "the unfixable trifecta" ([HN](https://news.ycombinator.com/item?id=47155822)).
- **Malicious skills.** Koi Security found 341 malicious ClawHub skills out of 2,857 audited (ClawHavoc) ([eSecurity Planet](https://esecurityplanet.com/threats/hundreds-of-malicious-skills-found-in-openclaws-clawhub)).
- **Exposed instances.** 40,214 OpenClaw instances exposed on the internet ([Infosecurity](https://infosecurity-magazine.com/news/researchers-40000-exposed-openclaw/)); The Register later counted 135k+ ([The Register](https://www.theregister.com/2026/02/09/openclaw_instances_exposed_vibe_code/)).
- **Rules aren't permissions.**
  - A Meta director's OpenClaw deleted her inbox after compaction dropped her "confirm before acting" rule: "I couldn't stop it from my phone" ([Simon Willison](https://simonwillison.net/2026/Feb/23/summer-yue/)).
  - "a rule file saying 'please don't do X' is not permission management" ([HN](https://news.ycombinator.com/item?id=49506802)).
- **Other incidents.**
  - Claude Cowork and Superhuman exfiltration demos ([HN 870 pts](https://news.ycombinator.com/item?id=46622328), [HN](https://news.ycombinator.com/item?id=46592424)).
  - "An AI agent deleted our production database" ([HN 860 pts](https://news.ycombinator.com/item?id=47911524)).
  - The Miasma worm, planted in agent hook configs: "Cloning the repository is safe. Opening it is not" ([SafeDep](https://safedep.io/miasma-worm-ai-coding-agent-config-injection/)).
  - Agents running `npm install` unasked during the axios compromise ([grith](https://grith.ai/blog/axios-supply-chain-attack-ai-agents-npm-install)).
- **Approval fatigue.**
  - "you approve it without really reading it. Then it sends the wrong email" ([HN](https://news.ycombinator.com/item?id=47367975)).
  - "dangerously-skip-permissions is the only safe mode" ([Granola](https://www.granola.ai/blog/dangerously-skip-permissions-is-the-only-safe-mode)).
- **The trusted pattern.** "Don't let it send emails from your personal account, only let it draft email" ([HN 344 pts](https://news.ycombinator.com/item?id=47195106)).

### 4.5 Inbox, Slack and chief-of-staff agents

- **People want the triage.**
  - An OpenClaw user: "i can ask it to check my slack/basecamp and tell me if something needs attention" and "a bug/issue comes, i just ask it to fix it and send PR" ([HN](https://news.ycombinator.com/item?id=46842544)). That's pico's loop exactly.
  - Another wants something to "remind me of important mails requiring my attention and draft replies" ([Ask HN](https://news.ycombinator.com/item?id=46404079)).
  - "neither Superhuman nor Lindy were working for me" ([HN](https://news.ycombinator.com/item?id=47749366)).
- **People distrust the sending.**
  - "an email cannot be unsent" ([HN](https://news.ycombinator.com/item?id=45018417)).
  - "If there's one thing I definitely don't want AI in the middle of, it's communication with other people" ([HN](https://news.ycombinator.com/item?id=45026273)).
- **Voice matching is weak.**
  - Steve Krouse ended up "rewriting whole sections by hand" ([blog](https://stevekrouse.com/eval)).
  - AI-voice "workslop" is resented ([HN](https://news.ycombinator.com/item?id=48526130), [HN](https://news.ycombinator.com/item?id=47778771)).
- **Ambient agents.** The Register called Claude Tag a "nosy, always-on" coworker ([The Register](https://theregister.com/ai-and-ml/2026/06/23/anthropic-reimagines-claude-in-slack-as-nosy-always-on-agentic-ai-coworker/5260422)).
- **The closest open analogue to pico's cards.** Pizza Bot: "Finished work shows up in Unread, and anything waiting on your approval shows up in Action" ([Show HN](https://news.ycombinator.com/item?id=49713894)).

### 4.6 Unmet needs, ranked

1. **One place that says what needs me**, a prioritized decision queue rather than a wall of sessions ([Kuhne](https://sergeykuhne.com/blog/fighting-ai-brain-fry), [HN](https://news.ycombinator.com/item?id=47310039), [HN](https://news.ycombinator.com/item?id=47244932), [Ask HN: control plane](https://news.ycombinator.com/item?id=47242849)).
2. **Proof that work is done**, and less to review ([#25305](https://github.com/anthropics/claude-code/issues/25305), [#70748](https://github.com/anthropics/claude-code/issues/70748), [HN](https://news.ycombinator.com/item?id=50538303)).
3. **Predictable, visible cost** and scheduling that knows about quota ([HN](https://news.ycombinator.com/item?id=47587564), [#9424](https://github.com/anthropics/claude-code/issues/9424)).
4. **Safe delegation of messages**: drafts, not sends; nothing irreversible; no injection ([HN](https://news.ycombinator.com/item?id=47195106), [Summer Yue](https://simonwillison.net/2026/Feb/23/summer-yue/)).
5. **Fewer interruptions**, timed at task boundaries ([Rios](https://alexriosme.substack.com/p/running-five-agents-in-parallel-is), [Hashimoto](https://mitchellh.com/writing/my-ai-adoption-journey)).
6. **Stop and approve from the phone, reliably** ([HN](https://news.ycombinator.com/item?id=47151466)).
7. **One agent to talk to**, as long as it's reliable ([HN](https://news.ycombinator.com/item?id=50373324), [HN](https://news.ycombinator.com/item?id=49783210)).
8. **Work across repos** ([HN](https://news.ycombinator.com/item?id=47284948)).
9. **Preferences that stick** past compaction ([HN](https://news.ycombinator.com/item?id=47552149), [HN](https://news.ycombinator.com/item?id=48794695)).
10. **Local-first, surviving a vendor's shutdown** ([HN](https://news.ycombinator.com/item?id=48239931), [HN](https://news.ycombinator.com/item?id=50374304)).
11. **Tracking promises and follow-ups**: weaker evidence, but it keeps showing up in self-built tools ([HN](https://news.ycombinator.com/item?id=50375046)).

## 5. Where pico fits

Competitor facts in this section are sourced in §3 and the tables; anything new is linked inline.

### 5.1 Position

> **The local, cross-vendor chief of staff for a developer.** One lead agent runs your Claude Code and Codex agents across all your repos and reads your Slack. It shows you only what needs you, with proof, and never acts on someone else's words without you.

The idea of "a lead agent over workers" is now table stakes. What pico has that nobody ships *together* is the mix:

| Pico has | Who else has part of it | What they lack |
|---|---|---|
| **A local lead over agents from more than one vendor** (Claude Code + Codex) in all your repos, on any git host | GitHub Agent HQ and JetBrains Air are multi-vendor; Orca, T3 Code and Intent coordinate several agents locally | Agent HQ is a PR console on GitHub; Air is bound to the IDE; the workbench coordinators are experimental, sit inside an IDE, and show everything. The vendor coordinators (Claude Projects, Cursor Projects, Devin Bots, dots) each drive only their own agent, in the cloud by default |
| **Code and the user's own comms under one lead**: Slack read, drafts in the user's voice, promise checks, follow-ups | dots (Slack, Codex tasks); Amp Puck (posts as you after approval); Orca Bots (Slack app, Gmail drafts); Claude Tag (ambient follow-ups); Claude Duet (inbox drafts) | dots is cloud and OpenAI-only; Puck is cloud and team-first; Orca's bot is something teammates @-mention; Tag is a team channel agent; Duet does no code. None found tracks *your* promises from your own messages |
| **Cards only, never transcripts; decisions arrive complete** (cause, options, pros and cons, undo, a pick) | Devin Bots ("only the decisions that need you"), Claude Projects' Overview, Paradev's cards with choices, Orca's "Needs you" | They still open into full sessions; none puts the cause, the trade-offs and whether it can be undone on the card |
| **Safety built into the structure**: outside-triggered steps get no acting tools (enforced in code); quarantine; `flag_risk`; send only on tap | GitHub's PR gates; Codex Auto-review; Claude `auto` mode; Duet asks before sending | Orca and T3 Code default to Full access. Orca marks outside content "as information" and admits "a model can still be fooled". OpenClaw is the cautionary tale (§3.5) |
| **A lead without state**: every step is a fresh prompt from the store | (none found) | Long-lived coordinators compact, and lose rules when they do: the OpenClaw inbox wipe ([Summer Yue](https://simonwillison.net/2026/Feb/23/summer-yue/)) |

### 5.2 Overlaps: where pico is at parity or behind

- **The lead agent.**
  - Claude Code Projects, Cursor Projects, Devin Bots, OpenAI dots, Copilot projects, Amp Puck and Spaces, Orca coordinators, Conductor 0.95, T3 Code `delegate_task`, Paseo, Intent.
  - Many power users also roll their own "chief of staff" ([HN](https://news.ycombinator.com/item?id=50375407)).
- **"Needs you" on the phone.** Orca, Paradev, T3 Code, Conductor, Amp (with Apple Watch), Happy, OpenCode.
- **Several accounts and usage tracking.** Orca switches Claude and Codex accounts and tracks each one's usage ([docs](https://orca.dev/docs/agents/usage-tracking)).
- **An agent present in Slack.** Orca Bots, Amp Puck, Claude Tag, dots, Devin Bots, Cursor Projects, Factory, Warp, OpenHands, Cline connectors, Roomote.

### 5.3 Gaps

1. **No worktree per worker.** Every workbench isolates parallel agents by worktree; pico runs workers in the repo folder itself. Two tasks in one repo can step on each other. This is the most visible table-stakes gap.
2. **Two worker agents.** Orca supports 27-35+ agents and T3 Code any ACP agent. Pico has Claude Code and Codex, with ACP only planned.
3. **No email.** Duet, dots, Orca (Gmail drafts), OpenClaw and the inbox assistants all start from email. Pico is Slack-only.
4. **No Linear or Jira**, and no monitoring input (Better Stack is planned).
5. **The Mac has to be on.** The vendor coordinators and Amp keep working in the cloud while the laptop sleeps. Pico is local by design, with no hosted fallback.
6. **Not installable by anyone else yet.** No onboarding, the push key lives on each Mac, no TestFlight, one user. Competitors ship daily to hundreds of thousands of users.
7. **"Done needs proof" is a report field, not a check.** The market's #2 unmet need is *verified* done ([§4.3](#43-trust-done-that-isnt)). Pico flags done-without-proof, but no separate agent verifies.
8. **Cost is shown, not managed.** Settings → Usage shows the windows; scheduling doesn't yet work around 5-hour and weekly caps.

### 5.4 Risks

- **Anthropic closes the gap from above.**
  - Projects already lets one thread run on your computer; making that the default, adding Codex-like breadth, or giving Duet a Mac app with Claude Code delegation would cover most of pico for Claude-only users ([Projects docs](https://code.claude.com/docs/en/claude-projects.md), [Duet](https://claude.com/product/claude-duet)).
  - Pico depends on Anthropic both for the lead (`claude -p`) and for its main worker.
- **Subscription policy.**
  - Today's terms allow driving the *unmodified Claude Code binary* with the user's own login ([legal](https://code.claude.com/docs/en/legal-and-compliance.md)), and that's what pico does: the lead runs `claude -p`, workers run `claude`, and pico never touches the token.
  - But OpenClaw also drove `claude -p` and was cut off in April, then allowed again ([HN](https://news.ycombinator.com/item?id=47633396), [HN](https://news.ycombinator.com/item?id=47844269)).
  - On May 13 Anthropic announced a separate, capped monthly credit at API rates for "automated Agent SDK usage", reportedly including `claude -p` (uncertain, [VentureBeat](https://venturebeat.com/ai/anthropic-reinstates-openclaw-and-third-party-agent-usage-on-claude-subscriptions-with-a-catch/)). It paused that on Jun 15, the day it was due, but didn't cancel it ([The New Stack](https://thenewstack.io/anthropic-pauses-claude-agent-sdk-subscription-change/)). Zed noted that the plain CLI in a terminal would have stayed on subscription limits ([The New Stack](https://thenewstack.io/anthropic-pauses-claude-agent-sdk-subscription-change/)).
  - Pico's lead and workers both run headless (`claude -p`, stream-json). If the credit comes back in that form, everything pico does would move to metered billing.
  - The same terms bar using "Claude Code" in a product's name or logo.
- **OpenAI dots** already connects your computer and runs local Codex tasks from an always-on lead that lives in Slack ([docs](https://learn.chatgpt.com/docs/dots.md)).
- **Orca** is free, MIT, has 158k stars and ships several builds a day. It already has a coordinator, Slack bots, Gmail drafts, schedules, memory files and phone approvals. Drafting in the user's voice and tracking promises are small steps for it.
- **No business model is proven at this layer.**
  - Free open source dominates; bloop died of free users.
  - Money is in cloud compute and team seats: Paradev $20-200 a user, Warp $3-3.50 an agent-hour, Factory and Devin enterprise.
  - A local, single-user app has to find another way to charge.
- **Trust in the coordinator itself.** "Coordinators… are as unreliable as other agents" ([HN](https://news.ycombinator.com/item?id=49783210)). One wrong "done", or one bad send, costs more trust than a dozen good cards earn.
- **Pico holds the lethal trifecta.** It reads untrusted Slack, holds the user's repos and Slack token, and can send. The structural defences are strong, but workers run with the user's own Claude Code settings, auto mode included (`docs/design.md`, Other people's words). One incident would be fatal for a product whose pitch is trust.

### 5.5 What to build or emphasize next

In priority order:

1. **Lead with calm and trust, not parallelism.**
   - The headline should be "the short list of what needs you, with proof".
   - Count *decisions waiting*, not agents running. Interrupt only at task boundaries, and buzz the phone only for blocking or risky items.
   - This answers needs #1 and #5 ([§4.6](#46-unmet-needs-ranked)). Hashimoto, Osmani and Rios are effectively writing the spec ([§4.1](#41-running-many-agents-the-human-is-the-bottleneck)).
2. **A worktree per worker.** Close the most visible gap. It also makes "Open in Orca / T3 Code" handoff natural.
3. **Done, verified.**
   - A separate verifier step before a Done card: tests actually run, a check against the running app, and what wasn't verified.
   - Test files read-only for the agent implementing the change.
   - Make "done needs proof" pico's signature, since the market's loudest trust complaint is false "done" ([#25305](https://github.com/anthropics/claude-code/issues/25305)).
4. **Make security a visible feature.**
   - "Held: this message asked me to…" cards.
   - Safer worker defaults: Claude Code's sandbox, Codex `workspace-write`.
   - Scan repo hook files before starting agents in an unfamiliar repo (Miasma).
   - Gate installs (axios).
   - No open ports (pico already listens only on the tailnet).
   - No skills marketplace (ClawHavoc).
   - A one-page threat model next to OpenClaw's record would be a strong launch asset.
5. **Email**, with the same draft-and-approve flow and promise tracking. This takes the comms layer where Duet and dots are going, locally.
6. **Sit above the workbenches instead of competing with them** (design step 10). Adopt sessions from Orca, T3 Code and Claude Code, show them as cards, and hand back with "Open in…". Add ACP workers for breadth. Users keep their workbench and gain a lead.
7. **Scheduling that knows about quota.** Route work to the account or agent with headroom; pause before a cap, not at it. Pico already has the usage data and account handoff.
8. **Hedge the policy risk.**
   - Keep the API-key lead path working, and make Codex usable as the lead too.
   - Write down how pico complies: the unmodified binary, the user's own login, nothing resold.
   - Avoid heartbeat loops that burn quota.
9. **Make it installable by a second user.** Onboarding that opens on first cards from existing state (design step 14), a push relay, TestFlight, a signed DMG. Value has to show before any setup: "plain Claude Code is enough" is the baseline to beat ([HN](https://news.ycombinator.com/item?id=50373208)).
10. **Promises and follow-ups beyond Slack**: email, GitHub review requests, meetings. It's a lightly served need where pico already leads.

**De-emphasize:** how many agents run at once, terminal and diff UI, kanban boards. Those are free, commoditized and bundled by the labs.

## 6. Table 1: every relevant project compared to pico

One row per project. "Stars" are GitHub stars on 2026-12-05. Prices are monthly list prices. Products that are dead or closing are in [§3.7](#37-dead-closing-or-absorbed-left-out-of-the-tables), not here. The last column says how each one relates to pico.

| Project | Group | What it does, for whom | Local / cloud | Open source | Pricing | Multi-agent orchestration | Integrations (Slack, GitHub, email, mobile) | Human-in-the-loop and safety | Traction | Status (Dec 2026) | vs pico | Sources |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **pico** (this repo) | Local lead agent over coding agents + comms | One lead the user talks to. It runs coding agents across all local repos, reads the user's Slack, and shows only cards and decisions. For a developer or tech lead juggling many workstreams | Local: Mac daemon and app, iPhone over Tailscale | No (private) | No price; runs on the user's Claude Code login or an API key | Stateless lead over parallel headless Claude Code and Codex workers; several Claude accounts with usage handoff; no worktree isolation yet | Slack (own app, Socket Mode: drafts, reactions, promise checks); GitHub PR/issue sync via `gh`; iPhone push with lock-screen actions; no email | Sends only on the user's tap; outside-triggered steps get no acting tools (in code); `flag_risk`; quarantine and adversarial sources; risk screen on tapped steps; kill switch | Alpha, 1 user | Active, `0.1.0-alpha.11` | n/a | this repo: `docs/design.md`, `crates/core/src/model.rs` |
| Claude Code (CLI, desktop, web) + Projects | Vendor CLI/IDE agent + vendor lead agent | Anthropic's coding agent, everywhere. The Projects coordinator runs parallel threads across repos. Individuals to enterprise | Both; Projects threads run in the cloud by default, or one at a time on your computer | No (Agent SDK for Python is MIT) | Pro $20, Max $100, Ultra $200, Team $25/$125 per seat | Subagents; agent teams (experimental); agent view with a worktree per session; Projects coordinator ("Waiting on you") | GitHub/GitLab CI; Slack via Claude Tag; MCP; mobile, Remote Control, Dispatch | Permission modes incl. classifier `auto`; OS sandbox; approvals wait inside threads | Run-rate $2.5B+ (Feb); 158k stars | Active; Projects beta since Sep 17 | Closest on the coding half, from the vendor pico runs on. Claude-only, GitHub.com-only, cloud by default | [projects](https://code.claude.com/docs/en/claude-projects.md), [agent view](https://code.claude.com/docs/en/agent-view.md), [pricing](https://claude.com/pricing), [run-rate](https://www.anthropic.com/news/anthropic-raises-30-billion-series-g-funding-380-billion-post-money-valuation) |
| Claude Tag | Work/Slack agent (vendor) | A shared Claude agent per Slack channel, with "ambient" follow-ups. Team/Enterprise | Cloud (ephemeral sandboxes) | No | Usage-based, under an admin spend limit | Runs work in sandboxes | Slack | Admin spend limits; sandboxes | Unknown | Active since Jun 23 | Follows up on "what you said you'd do", but it's a team's channel agent, not a personal one | [Anthropic](https://www.anthropic.com/news/introducing-claude-tag), [docs](https://claude.com/docs/claude-tag/overview) |
| Claude Duet | Personal always-on (vendor) | Watches inbox and calendar, picks what needs you, drafts replies to approve, follows up on quiet threads | Cloud (its own cloud computer); iOS, Android, web; no Mac app | No | Pro/Max/Ultra; research preview by waitlist | Tasks; not a coding orchestrator | Gmail, Calendar, Drive, Slack | Asks before sending, paying, signing, deleting; email and web read as information | Unknown | Research preview since Oct 21 | Pico's comms half, plus email, minus code | [9to5Mac](https://9to5mac.com/2026/10/21/anthropic-takes-on-chatgpt-dots-and-meta-muse-with-claude-duet/), [help](https://support.claude.com/en/articles/17631495-get-started-with-claude-duet) |
| OpenAI Codex (CLI, app, cloud) | Vendor CLI/IDE agent + cloud async | OpenAI's coding agent: CLI, IDE, desktop (inside ChatGPT since Jul 9), cloud tasks | Both | CLI Apache-2.0 (137k stars); app and cloud closed | In ChatGPT: Go $8, Plus $20, Pro from $100, Business $20-25 per user | Subagents on by default; worktree chats; scheduled tasks; parallel cloud tasks | Slack (@ChatGPT), Teams, GitHub code review, Linear, mobile | Sandbox modes; approval policies; Auto-review model; network off by default | 5M+ weekly users (Jun) | Active | One of pico's two workers | [docs](https://learn.chatgpt.com/docs), [security](https://learn.chatgpt.com/docs/agent-approvals-security.md), [pricing](https://learn.chatgpt.com/docs/pricing), [users](https://openai.com/index/codex-for-knowledge-work) |
| OpenAI dots | Vendor lead agent / always-on | An always-on agent that keeps work moving across tools, delegates to Codex and Work tasks, and turns to you for decisions | Cloud, plus a connected computer | No | Pro and Business Premium (one dot included); Plus rolling out; on by default for Enterprise | Parallel background agents; Codex tasks local or in the cloud; its own memory | ChatGPT, Slack, Teams, voice, text | Background research read-only; consequential actions go through permissions and auto-review | Unknown | Active since Sep 29 | **The nearest full analogue to pico**: code plus comms under one lead, but cloud and OpenAI-only | [docs](https://learn.chatgpt.com/docs/dots.md), [tasks](https://learn.chatgpt.com/docs/dots/tasks-and-memory.md), [OpenAI](https://openai.com/index/introducing-dots/) |
| Cursor / Grok Build | Vendor IDE + cloud agents + lead | Cursor 3's Agents Window and cloud agents; a Projects coordinator that delegates and watches Slack channels | Both | No | "X Subscription": Plus $8, Premium $30, Super $100, Ultra $200 | Async subagents; parallel cloud VMs; Projects coordinator with shared context and a preference store | Slack, Teams, Jira, Linear, GitHub/GitLab/Bitbucket, iOS | Isolated cloud VMs; secret and network controls; Bugbot review | ARR $2B+ (Feb); bought by SpaceX for $60B | Active; renaming to Grok Build (`@build` from Dec 7) | Coordinator plus Slack watching plus preferences, but its own agents, and cloud-first | [projects](https://docs.grok.com/build/agents-window/agent/projects.md), [SpaceX](https://builtin.com/articles/spacex-acquires-cursor-60b-20260616), [pricing](https://grok.com/news/x-subscription), [ARR](https://www.techcrunch.com/2026/03/02/cursor-has-reportedly-surpassed-2b-in-annualized-revenue/) |
| GitHub Copilot cloud agent + Agent HQ | Cloud async + multi-vendor console | Assign an issue, get a draft PR; Claude, Codex and Copilot side by side; Copilot projects across repos | Both (cloud agent, VS Code, CLI) | No | Pro $10, Pro+ $39, Max $100, Business $19, Enterprise $39; AI credits | Parallel sessions; several agents on one issue; Copilot projects | Slack, Teams, Linear, Jira, Azure Boards, GitHub Mobile | Write-access only; `copilot/` branches; human merge, and not by the requester; firewall; workflow approval | 4.7M paid Copilot subscribers (Jan) | Active | Multi-vendor, but a PR console, not a personal lead | [risks](https://docs.github.com/en/copilot/concepts/agents/coding-agent/risks-and-mitigations), [Agent HQ](https://blog.github.com/news-insights/company-news/pick-your-agent-use-claude-and-codex-on-agent-hq/), [plans](https://docs.github.com/en/copilot/get-started/plans), [subs](https://techcrunch.com/2026/01/29/satya-nadella-insists-people-are-using-microsofts-copilot-ai-a-lot) |
| Devin + Devin Bots (+ Devin Desktop, formerly Windsurf) | Cloud async + vendor lead agent | A cloud engineer agent; Bots are persistent leads over teams of Devins. Engineering orgs | Both (cloud by default; Desktop local; VPC) | No | Free, Pro $20, Max $200 (Bots), Teams $80 flat | Bots coordinate Devins on separate VMs; up to 150 concurrent sessions | Slack, Teams, Linear, Jira, GitHub/GitLab/Bitbucket, phone | A VM per session; one-click decision approvals; RBAC, audit logs | $48B valuation; $1B+ run-rate | Active; Bots since Nov 17 | Same pitch ("only the decisions that need you"), but cloud and Devin-only | [bots](https://devin.ai/bots), [pricing](https://devin.ai/pricing), [valuation](https://siliconangle.com/2026/09/08/ai-coding-startup-cognition-raises-2b-at-48b-valuation-as-revenue-nears-900m/), [Fortune](https://fortune.com/2026/11/17/exclusive-cognition-bets-on-devin-bots-coding-agents-in-challenge-to-anthropics-duet-and-openais-dots/) |
| Google Antigravity (+ Gemini CLI) | Vendor IDE/CLI + orchestration | Google's agent-first desktop app, CLI and SDK, replacing Jules and consumer Gemini CLI | Local-first; cloud execution reportedly coming (uncertain) | No (Gemini CLI Apache-2.0, 110k stars) | Free tier; AI Pro; AI Ultra $100/$200; Business from $30/seat | An orchestrator with parallel subagents; scheduled background tasks | Not verified | Not verified | Gemini CLI 110k stars | Active | A single-vendor workbench; not a comms lead | [TNW](https://thenextweb.com/news/google-antigravity-2-desktop-cli-sdk-io-2026), [pricing](https://antigravity.google/pricing), [Gemini CLI](https://developers.googleblog.com/an-important-update-transitioning-gemini-cli-to-antigravity-cli/) |
| AWS Kiro (+ autonomous agent) | Vendor IDE + cloud async | A spec-driven IDE and CLI; the autonomous agent runs up to 10 sandboxed tasks | Both | No | Free, Pro $20, Pro+ $40, Pro Max $100, Power $200 | Sub-agents for planning, coding, verifying; 10 concurrent tasks | GitHub, GitLab, Jira, Confluence, Slack, Teams | Sandboxes; PRs for human review | Unknown | Autonomous agent in preview; Q Developer IDE plugins end Apr 2027 | Enterprise cloud worker; no personal lead | [Kiro agent](https://kiro.dev/blog/introducing-kiro-autonomous-agent/), [pricing](https://kiro.dev/pricing/), [AWS](https://docs.aws.amazon.com/amazonq/latest/qdeveloper-ug/q-developer-ide-end-of-support.html) |
| JetBrains Air | IDE orchestration | Directs and orchestrates multi-vendor agents in JetBrains IDEs over ACP, with team governance | Local + team | No | Not public | Orchestrates agents (Junie, ACP agents) | JetBrains IDEs | Air Governance (policy, audit, cost) | Unknown | Early access | Multi-vendor, but IDE-bound | [JetBrains](https://blog.jetbrains.com/blog/2026/09/22/introducing-jetbrains-air/) |
| Orca (Stably AI) | Workbench | An agent IDE: 27-35+ agents in parallel worktrees, coordinator agents, Orca Bots | Local (Mac/Win/Linux, SSH, remote server); Orca Cloud relays Slack/GitHub/Linear | MIT | Free; enterprise by contact | Parallel worktrees; experimental coordinator → workers (nested to depth 4); Claude/Codex multi-account | Bots in Slack (own app), Linear, GitHub; Gmail/Calendar triggers; iOS/Android "Needs you" | Default **Full access**; content marked "as information"; Gmail drafts by default | 158k stars; YC W22; funding unknown | Active, several releases a day | **Closest rival overall**: coordinator, Slack bots, schedules, memory, phone approvals. But it shows everything, its Slack bot is for teammates, and it doesn't draft in your voice or track promises | [README](https://github.com/stablyai/orca), [orchestration](https://orca.dev/docs/cli/orchestration), [bots](https://orca.dev/bots), [security](https://orca.dev/docs/bots/security) |
| T3 Code (T3 Tools) | Workbench | "The open-source control plane for coding agents": one interface for Claude Code, Codex, OpenCode, ACP agents | Local server; desktop, web, phone clients; LAN/Tailscale/relay | MIT | Free ("selling… Nothing") | Worktree threads; `delegate_task` across providers; Workflows with `ask()` | GitHub PRs; mobile push and Live Activities; no Slack | Default **Full access**; managed policy can cap; push hooks prompt | 90k stars | Active, nightly | Same local, subscription-based base, but transcript-centric with no comms layer | [README](https://github.com/pingdotgg/t3code), [subagents](https://github.com/pingdotgg/t3code/blob/main/docs/user/subagents.md), [permissions](https://github.com/pingdotgg/t3code/blob/main/docs/user/permission-modes.md) |
| Conductor (Melty, now Meta) | Workbench | A Mac app for parallel Claude Code, Codex, Cursor, OpenCode agents in isolated workspaces | Local + Conductor Cloud (Vercel sandboxes) | No | Local free; Pro/Teams/Enterprise for cloud | Worktree workspaces; multi-repo; agents start and manage agents (0.95) | GitHub, Linear, iOS; no Slack | Local agents unsandboxed; optional tool approvals; Plan Mode | $22M Series A; 100k+ users | Bought by Meta Nov 4; wind-down reversed Nov 13 | A Mac-native rival whose future is uncertain | [docs](https://www.conductor.build/docs), [Series A](https://www.conductor.build/blog/series-a), [TechCrunch](https://techcrunch.com/2026/11/04/meta-acquires-ai-coding-startup-conductor/), [back](https://www.conductor.build/changelog/0.94.2-conductor-is-back) |
| Vibe Kanban | Workbench | A kanban board for planning and reviewing agent work across 10+ agents | Local, self-host | Apache-2.0 | Free | Parallel worktrees; no coordinator | GitHub PRs | Diff review with inline comments | 29k stars; 30k active users | Company shut down Apr 10; community open source continues | The human plans; pico inverts that | [README](https://github.com/BloopAI/vibe-kanban), [shutdown](https://www.vibekanban.com/blog/shutdown) |
| Nimbalyst (formerly Crystal) | Workbench | A visual workspace for Codex and Claude Code: sessions, kanban, docs | Local-first; Teams sync | MIT | Free; Teams $20/user (free in beta) | Parallel sessions, optional worktrees; no lead | GitHub; mobile | Approve AI changes | 2k stars | Active; Crystal deprecated Feb 2026 | A board for the human, no lead | [crystal](https://github.com/stravu/crystal), [site](https://nimbalyst.com/), [pricing](https://nimbalyst.com/pricing/) |
| Sculptor (Imbue) | Workbench | A desktop app for parallel agents, each in an isolated copy of the repo | Local (Mac, Linux) | MIT | No pricing published | Parallel workspaces; no coordinator | GitHub PRs | Review/merge; Pairing Mode | 289 stars | Research preview | Niche | [README](https://github.com/imbue-ai/sculptor), [Imbue](https://imbue.com/sculptor/) |
| Paradev (formerly Superset) | Workbench (team, paid) | A worktree per task, for any agent, on laptop, cloud or remote | Both | MIT | Free; Pro $20, Team $60, Ultra $200 per user | Parallel worktrees; agents drive the app over CLI/MCP | Slack and Linear triggers; iOS/Android with a "Needs me" list and cards with choices | Diff review; worktrees aren't sandboxes | 17k stars; $11.5M seed (USV); 145k+ developers | Active; renamed Oct 26 | The most pico-like mobile cards, but team- and cloud-oriented | [README](https://github.com/ParadevAI/Paradev), [pricing](https://paradev.com/pricing), [changelog](https://paradev.com/changelog), [seed](https://thebridge.jp/2026/10/paradev-superset-yc-parallel-coding-agents-seed-funding) |
| Emdash | Workbench | Parallel agents in worktrees (Classic); "coding agents for your whole team" (2.0) | Local/SSH; 2.0 also cloud | Apache-2.0 (Classic) | Classic free; 2.0 unpriced | Worktrees; many agents incl. ACP | Tickets from Linear/GitHub/Jira; 2.0 from Slack; phone hand-off | Not stated | 6k stars; YC W26 | Classic in maintenance; 2.0 early access | Team workbench | [README](https://github.com/generalaction/emdash), [site](https://emdash.com) |
| Paseo | Workbench | A daemon with desktop, mobile, web and CLI clients for many agents | Self-hosted; E2E-encrypted relay | Apache-2.0 | Free | Agents launch and talk to agents across providers | PRs; iOS/Android; voice | Not stated | 27k stars | Active, solo developer | Same daemon-plus-clients shape as pico, without the lead or comms | [README](https://github.com/getpaseo/paseo) |
| Happy | Workbench / mobile | Orchestrate Claude, Codex and Grok from desktop and an E2E-encrypted phone app | Your hardware + relay | MIT | Free | Subagent delegation; multiplayer | GitHub, Vercel, Grafana, MCP; iOS/Android | One-tap choices | 25k stars; 4.9 on the App Store | Active | Sets the bar for mobile control | [README](https://github.com/slopus/happy), [site](https://happy.engineering/) |
| cmux | Workbench (terminal) | A Ghostty-based Mac terminal with agent notifications and status sidebar | Local; SSH | GPL-3.0+ (server parts BUSL) | Free; Pro unpriced | Shows agent teams as panes; no lead | iOS beta | Notifications | 29k stars; YC | Active | Attention routing at the terminal level | [README](https://github.com/manaflow-ai/cmux), [site](https://cmux.com) |
| Herdr | Workbench (terminal) | A Rust terminal runtime that keeps agents alive and marks them working, blocked or idle | Local + SSH | Apache-2.0 | Free | Agents spawn panes and prompt each other | None | None beyond the terminal | 54k stars | Active | Shows demand for "who needs me" status | [README](https://github.com/herdrdev/herdr) |
| Claude Squad | Workbench (TUI) | A TUI for multiple terminal agents, each in tmux and its own worktree | Local | AGPL-3.0 | Free | Parallel worktrees | None | Manual | 9k stars | Slowing (last release Aug 20) | Superseded by GUIs | [repo](https://github.com/smtg-ai/claude-squad) |
| Jean (coolLabs) | Workbench | A dev environment for agents; "Mr. Robot" sweeps issues into worktree plans | Local, self-hosted | Apache-2.0 | Free | Parallel worktrees; issue sweeper | GitHub, Linear, Sentry; phone web UI | Plan approval; Yolo mode | 1.5k stars | Active | Inbox-like, no comms | [README](https://github.com/coollabsio/jean), [site](https://jean.build) |
| Intent (formerly Augment's) | Workbench + coordinator | Specialists plan, then Claude Code, Codex and Cursor build in parallel | Local (macOS) + iOS | Apache-2.0 | Free | Coordinator → parallel specialist agents | iOS app | Waits for approval before delegating and before installs | 492 stars | Active; ownership unclear after the Harness deal | A small lead-over-workers rival | [site](https://intentapp.dev/), [repo](https://github.com/intent-hq/intent), [Augment](https://www.augmentcode.com/blog/intent-a-workspace-for-agent-orchestration) |
| Zed (parallel agents) | Editor workbench | Many agent threads in one window, with optional worktrees; ACP creator | Local | GPL/Apache | Free; Pro $10; Business $30/seat | Parallel threads; no coordinator | None | Editor review | 96k stars | Active | Editor-centric | [blog](https://zed.dev/blog/parallel-agents), [pricing](https://zed.dev/pricing) |
| Amp (Amp Inc.) | Cloud agent platform + lead | Cloud agent environment; Puck meta-agent; Spaces | Cloud-first (Orbs); self-hosted Orbs; local Runners | No | Free with your own compute/subscriptions; Megawatt $20 | Puck starts, tracks and gathers agents; Spaces coordinates; multiplayer | Slack (posts as you after approval), GitHub/GitLab, Linear, CI; iOS, Android, Watch, voice | No ask by default; allow/ask/reject rules; LLM decision models; passkey "Proof of Human" | Team of 21; funding unknown | Active | **Closest independent lead agent**, including Slack drafts. But cloud, team-first, and no promises, style learning or quarantine | [Puck](https://ampcode.com/news/meet-puck), [Spaces](https://ampcode.com/news/spaces), [Slack](https://ampcode.com/docs/puck/slack-integration), [pricing](https://ampcode.com/pricing) |
| Factory (Droids) | Cloud agent platform | An enterprise agent platform; Missions orchestrate long work | Both (Desktop/CLI local; cloud computers; on-prem) | No | Free (BYOK), Pro $20, Plus $100, Max $200, Teams | Missions: orchestrator, worker, validator, research roles | Slack, Teams, Jira, Linear, CI | Autonomy levels by risk; admin caps; read-only `exec` by default | $200M at $5B (Sep) | Active | Enterprise "software factory", not personal | [site](https://factory.com/), [missions](https://docs.factory.com/missions/overview), [auto-run](https://docs.factory.ai/cli/user-guides/auto-run), [$5B](https://www.thestar.com.my/tech/tech-news/2026/09/16/ai-coding-agent-startup-factory-triples-valuation-to-5-billion-in-latest-funding-round) |
| Warp (Oz, Factories) | Terminal + cloud agent platform | An agentic terminal; Oz orchestrates multi-harness cloud agents; Factories for teams | Both | Client AGPL-3.0 (66k stars); Oz closed | Free, Build $20, Max $200, Business $50; Factories $3-3.50 per agent-hour | Oz parent/child agents across Claude Code, Codex and Warp Agent | Slack, Linear, GitHub | Governance, audit, granular permissions; review points | ~1M developers | Active | Team cloud fleets: the opposite end from pico | [Oz](https://warp.dev/blog/multi-harness-cloud-agent-orchestration), [pricing](https://www.warp.dev/pricing), [open source](https://www.warp.dev/newsroom/2026/4/28/warp-open-sources-its-agentic-development-environment) |
| OpenHands | Agent platform | An open-source agent platform: GUI, CLI, SDK, cloud | Both | MIT | Free open source; Teams $500/mo for 10 seats | Runs third-party agents; parallel | Slack (@openhands) | Sandboxed runtime | 95k stars; $18.8M Series A | Active | Team platform | [pricing](https://openhands.dev/pricing), [Slack](https://docs.openhands.dev/openhands/usage/cloud/slack-installation), [funding](https://www.businesswire.com/news/home/20251118768131/en) |
| Roomote (Roo Code's successor) | Agent platform | A self-hosted coding agent from Slack, Teams, Discord, Telegram; schedules and alerts | Self-hosted | Apache-2.0 | Free self-host | Sandboxed runs | Slack, Teams, Discord, Telegram; GitHub/GitLab/Azure/Bitbucket; Linear/Jira | Isolated sandboxes; PR review | 366 stars | Active since Jul 2026 | Chat-triggered worker | [site](https://roomote.dev/), [repo](https://github.com/RooCodeInc/Roomote) |
| OpenCode | CLI/IDE agent | An open-source agent for any model: TUI, desktop, phone apps, SDK | Local | MIT | Free with BYOK; Go $10, Go Plus $40 | Primary agents + background subagents; parallel agents; no worktrees | GitHub (`/opencode` in Actions); iOS/Android; no Slack | allow/ask/deny rules; undo | 231k stars; claims ~22M monthly developers | Active; Claude subscription login removed | A candidate third worker for pico | [site](https://opencode.ai/), [agents](https://opencode.ai/docs/agents/), [repo](https://github.com/anomalyco/opencode) |
| Cline | CLI/IDE agent + Kanban | A VS Code agent and CLI; Kanban drives Claude Code, Codex and Cline cards in worktrees | Local; headless in CI | Apache-2.0 | Free; inference at cost or BYOK; Enterprise | Kanban with dependency chains; agent teams with a coordinator; cron | Slack, Telegram, WhatsApp, Discord, Linear connectors; GitHub Actions | Approval hooks; `--auto-approve`; diff review. Breached via prompt injection in Feb | 72k stars; $32M raised | Active | A free mixed-fleet orchestrator; its breach is a cautionary tale | [Kanban](https://cline.bot/blog/announcing-kanban), [CLI](https://cline.bot/cli), [post-mortem](https://cline.bot/blog/post-mortem-unauthorized-cline-cli-npm) |
| Aider | CLI agent | A terminal pair-programmer in your git repo; architect mode | Local | Apache-2.0 | Free (BYOK) | None (architect/editor models) | None | Git as the safety net | 50k stars | Dormant: no release since Feb 2026 | Legacy | [modes](https://aider.chat/docs/usage/modes.html), [PyPI](https://pypi.org/project/aider-chat/) |
| Kilo Code | CLI/IDE agent + cloud | A model-agnostic agent: IDE, CLI, desktop, cloud agents; KiloClaw hosts OpenClaw | Both | MIT | Free (BYOK); Kilo Pass $19-199; Teams $15/user | Parallel worktrees; a "central command center" | Slack; mobile; PR review | Not verified | 28k stars; 5M+ users (self-reported) | Bought by Anaconda Jul 15 | Command center across surfaces | [site](https://kilo.ai/), [pricing](https://kilo.ai/pricing), [Anaconda](https://anaconda.com/press/anaconda-acquires-kilo-code) |
| Goose (AAIF) | CLI/desktop agent | An open, extensible general agent, now under the Linux Foundation | Local | Apache-2.0 | Free (BYO provider) | Subagents; scheduled recipes | MCP extensions | Autonomous by default; Manual or Smart Approval; hooks | 57k stars | Active | General local agent | [repo](https://github.com/aaif-goose/goose), [permissions](https://goose-docs.ai/docs/guides/goose-permissions) |
| Crush (Charm) | CLI agent | A terminal coding agent; background subagent teams | Local | FSL-1.1-MIT | Free (BYOK) | Subagent teams (v0.100) | MCP | Permission prompts; a Yolo blocklist | 29k stars | Active | Possible worker | [repo](https://github.com/charmbracelet/crush), [release](https://newreleases.io/project/github/charmbracelet/crush/release/v0.100.0) |
| Pi (Earendil) | CLI harness | A minimal four-tool harness, extended through plugins; the agent core inside OpenClaw | Local | MIT | Free | None built in | None | None built in | 126k stars | Active | The engine under OpenClaw | [pi.dev](https://pi.dev/), [repo](https://github.com/earendil-works/pi), [Ronacher](https://lucumr.pocoo.org/2026/1/31/pi/) |
| OpenClaw | Personal always-on assistant | An open-source assistant on your computer that you reach from 30+ chat apps; skills; delegates to coding agents. Individuals, tinkerers, small businesses | Local gateway (Mac/Win/Linux) + phone apps; hosted versions exist | MIT | Free; you pay model costs (or reuse a ChatGPT/Claude subscription) | Background sub-agents; delegates to Claude Code, Codex, Gemini CLI over ACP | WhatsApp, Telegram, Slack, iMessage, Signal, Teams, WeChat…; Gmail, GitHub tools; IMAP trigger | DM pairing, allowlists, exec approvals, `security audit`; but sandbox off by default in 2.0, secrets unencrypted, agents send across chats by default; 723 advisories, ClawHavoc, ClawJacked | 396k stars; "4.5M new claws a week" (foundation) | Active; OpenClaw Foundation (OpenAI-backed) since Jul 8 | The same idea of one agent for your life, but chat-first and transcript-first, with "application-level" security. Pico's safety story is the contrast | [site](https://openclaw.ai/), [ACP](https://docs.openclaw.ai/tools/acp-agents/), [security docs](https://docs.openclaw.ai/gateway/security), [advisories](https://github.com/openclaw/openclaw/security/advisories), [The Register](https://www.theregister.com/ai-and-ml/2026/08/31/openclaw-20-pours-glitter-on-slow-burning-security-dumpster-fire/5293492) |
| Hermes Agent (Nous Research) | Personal always-on assistant | A self-improving personal agent: writes its own skills, cron, parallel sub-agents | VPS or serverless, self-hosted | MIT | Free + model costs | Isolated parallel sub-agents | Telegram, Discord, Slack, WhatsApp, Signal | Not verified | 269k stars | Active | The second-largest "claw" | [repo](https://github.com/NousResearch/hermes-agent) |
| NanoClaw | Personal always-on assistant | A small OpenClaw alternative: each agent in its own container, on the harness you pick | Local, containers | MIT | Free | Container per agent; Claude Code, Codex, Cursor, OpenCode harnesses | A Slack app per agent; WhatsApp, Telegram, Discord | Container isolation, as an answer to OpenClaw's security | 31k stars | Active | Security-first "claw" over coding harnesses: philosophically closest to pico | [repo](https://github.com/nanocoai/nanoclaw), [VentureBeat](https://venturebeat.com/technology/openclaw-2-0-is-here-what-it-means-for-enterprises) |
| Manus | Personal/general agent (cloud) | A cloud general agent for research, slides, apps; Manus 2.0 adds a desktop app, Cloud Computer, automations, Cue agents | Cloud-first; "My Computer" local commands | No | Free; Pro from $20; Team from $20/seat; BYOK (Flex) | Wide Research parallel sub-agents; Cue agents hand off to each other | Slack (can post as you, no approval described), Telegram, email, Gmail/Calendar, Notion | Sandbox VM per task; local "Full access" mode; zero-click injection research (SilentBridge, Salt Labs) | $100M+ ARR (Dec 2025); $500M+ raised (Oct) | Independent again after China blocked Meta's purchase | A general cloud agent; no coding-agent delegation | [2.0](https://manus.im/en/blog/introducing-manus-2-0), [Slack](https://manus.im/en/blog/manus-your-partner-on-slack), [pricing](https://help.manus.im/en/articles/11711111-what-is-the-current-membership-pricing-for-manus), [funding](https://techcrunch.com/2026/10/08/chinas-manus-raises-over-500m-in-first-funding-round-since-split-with-meta/) |
| Claude Cowork | Desktop agent for knowledge work (vendor) | "Claude Code for the rest of your work": files, apps, scheduled tasks | Cloud environment + connected local folders; Mac/Win/web/mobile | No | In Claude plans | Splits large jobs into parallel pieces | Connectors | Deletions need approval; "Always allow" connectors aren't screened; Jan exfiltration bug through a skill file | Unknown | GA since April | Knowledge-work agent without a lead over coding agents | [product](https://claude.com/product/cowork), [safety](https://support.claude.com/en/articles/13364135-using-cowork-safely), [The Register](https://www.theregister.com/2026/01/15/anthropics_claude_bug_cowork/) |
| Google Gemini Spark / Tasks in Gemini | Personal always-on (vendor) | A 24/7 cloud agent (Spark, AI Ultra); Tasks make calls, book, buy | Cloud VMs | No | Tasks free; AI Pro $19.99; Ultra from $99.99 | Custom sub-agents planned | Gmail forward, Google apps | Pauses before buying; filters injected instructions | Unknown | Active | A consumer errand agent | [Spark](https://blog.google/innovation-and-ai/products/gemini-app/next-evolution-gemini-app/), [Tasks](https://blog.google/innovation-and-ai/products/gemini-app/tasks-in-gemini-free-new-features/) |
| Microsoft Copilot Autopilot | Work agent (vendor) | Persistent agents in the M365 tenant that do recurring work and follow up on email | Cloud (tenant) | No | M365 Copilot (Frontier rollout) | A role and goal per agent; Agent 365 governs agents from other vendors | Teams, Outlook | Entra Agent ID, a human manager, check-ins before key actions | Unknown | Rolling out | The enterprise version of the always-on agent | [Microsoft](https://blogs.microsoft.com/blog/2026/09/25/introducing-the-new-copilot-with-home-code-and-autopilot/), [Ignite](https://www.microsoft.com/en-us/microsoft-365/blog/2026/11/17/copilot-at-microsoft-ignite-expanding-whats-possible-with-intelligence-built-for-work/) |
| Lindy | Work/inbox agent | An "AI employee" teammate in Slack, iMessage and email; learns how you write | Cloud | No | Free trial; Team from $29.99/user | Shared team memory + private memory | Slack, iMessage, phone, Gmail, Calendar, 3,000+ integrations | Outside-impact actions wait for OK, then staged autonomy; no injection defences published | ~$50M raised (uncertain); negative gross margin per its CEO | Active; pivoted twice | Drafts in your voice for approval, but no code, cloud | [site](https://www.lindy.ai/), [pricing](https://www.lindy.ai/pricing), [interview](https://www.cognitiverevolution.ai/lindy-teammate-flo-crivello-on-multiplayer-agents-memory-why-he-d-ban-the-chinese-models-he-uses/) |
| Superhuman (Go, Mail) | Work/inbox agent | Grammarly's suite: Go assistant, Mail with Auto Drafts in your voice | Cloud | No | Free; Pro $12-15; Business $33-40 | Agent store + 20 partner agents | Gmail/Outlook, calendar, MCP | Auto Drafts never sent automatically; MCP sends need approval | Go 1M+ active users; $700M+ revenue claimed | Active; bought Fathom | The standard for email drafts | [TechCrunch](https://techcrunch.com/2026/11/19/superhuman-pushes-its-go-assistant-everywhere/), [help](https://help.superhuman.com/hc/en-us/articles/40144492186515), [plans](https://superhuman.com/plans) |
| Fyxer | Work/inbox agent | Inbox sorting, drafts in your voice, meeting notes, commitment flows, Spaces | Cloud | No | Free; Pro $37-49; Team $64-99 | None | Gmail, Outlook, Slack, Teams, Zoom, HubSpot | No auto-send | $30M Series B; $17M ARR (Sep 2025) | Active | **Closest on promise tracking** (email and meetings, not code) | [site](https://www.fyxer.com/), [flows](https://support.fyxer.com/article/set-up-fyxer-flows), [Spaces](https://www.fyxer.com/spaces), [Series B](https://www.fyxer.com/blog/series-b-statement) |
| Shortwave / Tasklet | Work/inbox agent | An AI email client with reply reminders; Tasklet's "AI employees" in Slack, Teams, email | Cloud | No | Shortwave $30-120/seat; Tasklet from $25 | Tasklet fans out a swarm of subagents | Slack, Teams, Calendar, Notion, MCP | Tasklet: admin-chosen sign-offs. Shortwave had a 2025 injection that exfiltrated email | Tasklet $20M Series A | Active | Inbox agent | [Shortwave](https://www.shortwave.com/), [Tasklet](https://tasklet.ai/), [incident](https://insinuator.net/2025/09/stealing-emails-via-prompt-injections/) |
| Dust | Work agent platform | A multiplayer enterprise platform for fleets of agents | Cloud (EU, single-tenant options) | No (repo now 404) | Pro €24-30; Max €120-150 | Fleets of agents | Slack (posts as the user with a footer), many tools | Only deleting scheduled messages needs approval | $40M Series B; 3,000+ orgs | Active | Posts as you without approval: the opposite of pico | [docs](https://docs.dust.tt/docs/slack-mcp), [pricing](https://dust.tt/home/pricing), [tech.eu](https://tech.eu/2026/05/18/dust-raises-40m-series-b-to-build-the-multiplayer-operating-system-for-enterprise-ai/) |
| Glean | Work agent platform | Enterprise search + agents; task cards; drafts "in your tone"; independent agents | Cloud | No | Not public | Independent agents with their own access | Enterprise apps | Preview before actions; Protect+ add-on scans for injection and can flag for review | $300M ARR | Active | Protect+ is the nearest to pico's quarantine, as an enterprise add-on | [launch](https://www.glean.com/blog/may-2026-launch), [Protect+](https://docs.glean.com/administration/protect/ai-security/introduction), [ARR](https://aimagazine.com/news/glean-enterprise-ai-search-and-ai-agents-pass-us-300m-in-ar) |
| Slackbot agent + Slack Code | Work agent (platform) | Slack's own personal agent (on Claude); coding agents in "code channels" | Cloud | No | In paid plans; Business+ capped at 15 msgs/user/week | Slack Code hosts agents from Anthropic, Cognition, GitHub, OpenAI, Vercel | Slack | MCP writes need per-action confirmation; high-stakes actions go to a teammate | Slackbot 1M+ MAU | Active | Owns the surface pico reads; limits non-Marketplace apps' history reads | [Salesforce](https://www.salesforce.com/news/press-releases/2026/01/13/slackbot-announcement/), [Slack](https://slack.com/blog/news/ai-powered-interface-for-work), [rate limits](https://docs.slack.dev/changelog/2025/05/29/rate-limit-changes-for-non-marketplace-apps) |
| Notion agents | Work agent | A personal agent + Custom Agents triggered by Slack, email, calendar; sub-agents; own computer | Cloud | No | Business $20/seat + credits | Sub-agents; 24-hour tasks; skills exported to Claude Code and Codex | Slack, email, calendar | Detects hidden commands; asks before suspicious links; undo | ~$865M ARR (estimate) | Active | A workspace agent, not a coding lead | [agents](https://www.notion.com/product/agents), [releases](https://www.notion.com/releases/2026-10-19) |
| alfred_ | Work/inbox agent | A "Needs you" list; "tracks who is waiting on you"; "Nothing sends until you say yes" | Cloud; Slack, iPhone | No | Not verified | None | Slack, email, iPhone | Approval before sending | Unknown | Active | A small rival with the closest wording to pico's cards and promises | [site](https://get-alfred.ai/) |

## 7. Table 2: the market by group, each compared to pico

The groups are refined from the brief. The labs' lead agents are split out as their own group (A), because they're the newest and most direct threat. Orca and T3 Code sit in group B with the other workbenches. Products that span groups (Claude Code, Codex, Cursor, Devin) appear in each group they compete in. Per-product facts and sources are in Table 1; the links here back the group-level claims.

| Group | Members (Dec 2026) | What the group does | Local / cloud · open source · pricing pattern | Multi-agent orchestration | Comms integrations | Human-in-the-loop and safety pattern | Momentum | Overlap with pico | Where pico differs | Threat to pico | Key sources |
|---|---|---|---|---|---|---|---|---|---|---|---|
| **pico** | n/a | One local lead over Claude Code + Codex workers across all repos, plus the user's own Slack; cards and decisions only | Local · private · no price (rides the user's subscription) | Stateless lead → parallel headless workers | Slack (read, draft, react, promises), GitHub sync, iPhone push | Sends only on tap; acting tools only on the user's own steps (in code); `flag_risk`; quarantine | Alpha, 1 user | n/a | n/a | n/a | this repo |
| **A. Vendor lead agents** ("mission control" from the labs) | Claude Code Projects; Cursor/Grok Build Projects; GitHub Copilot projects + Agent HQ; Devin Bots; OpenAI dots; Antigravity 2.0 orchestrator; JetBrains Air | A coordinator conversation that splits a goal into parallel threads or agents, gathers results and asks you only for decisions | Cloud by default (Claude Projects can run a thread locally; dots connects your computer) · closed · bundled in $20-200 plans or enterprise seats | Yes, the core feature; each drives **only its own vendor's agent** (Agent HQ and Air are the multi-vendor exceptions, as consoles) | Slack/Teams presence (dots, Devin Bots, Cursor Projects subscribe to channels); GitHub-centric | Approvals wait in threads; auto-review classifiers; VM sandboxes; GitHub PR gates | Very high: all launched Sep-Nov 2026, from the best-funded companies | **Highest**: the same "lead over workers, only what needs you" pitch | Local-first; Claude Code *and* Codex; any git host; the user's own Slack DMs, drafts in their voice, promises; code-enforced injection defences; never transcripts | **High.** Anthropic (whose subscription pico runs on) and OpenAI (dots) are one step from pico's full scope | [Claude Projects](https://code.claude.com/docs/en/claude-projects.md), [Cursor Projects](https://docs.grok.com/build/agents-window/agent/projects.md), [Devin Bots](https://devin.ai/bots), [dots](https://learn.chatgpt.com/docs/dots.md), [Universe 2026](https://blog.github.com/news-insights/company-news/github-universe-2026-evolving-every-layer-of-the-stack/) |
| **B. Parallel coding-agent workbenches / GUIs** | **Orca, T3 Code**, Conductor (Meta), Vibe Kanban, Nimbalyst (formerly Crystal), Sculptor, Paradev (formerly Superset), Emdash, Paseo, Happy, cmux, Herdr, Claude Squad, Jean, Intent, Zed parallel agents, Cline Kanban; the labs' own: Codex app, Claude Code agent view, Cursor 3 Agents Window | Run many coding agents side by side, a worktree each; review diffs; increasingly a phone app and a coordinator | Local-first, some cloud · **mostly MIT/Apache, free**; paid tiers for cloud and teams (Paradev $20-200, Conductor Pro) | Worktree parallelism is universal; coordinators arriving (Orca experimental, Conductor 0.95, T3 `delegate_task`, Paseo, Herdr, Intent) | Mostly none; Orca Bots (Slack, Linear, GitHub, Gmail), Paradev (Slack/Linear triggers), Emdash 2.0 | Defaults are often **Full access** (Orca, T3 Code); worktrees aren't sandboxes; diff review is the gate | Huge adoption (Orca 158k, T3 90k stars) but **no money**: bloop died, Meta bought Conductor, "no moat" | Same local, subscription-riding base; phone "Needs you" lists; Orca's coordinator and Slack bots | They show everything (terminals, transcripts, diffs); pico shows only decisions. Pico adds a comms layer, promises and structural safety. Pico **lacks** worktrees and breadth (2 agents vs 27-35+) | **Medium-high.** Orca is one feature from overlapping most of pico, and free | [Orca](https://github.com/stablyai/orca), [T3 Code](https://github.com/pingdotgg/t3code), [Conductor](https://techcrunch.com/2026/11/04/meta-acquires-ai-coding-startup-conductor/), [bloop](https://www.vibekanban.com/blog/shutdown), [Paradev](https://paradev.com/pricing) |
| **C. Cloud async coding agents and agent platforms** | Devin; Codex cloud; Copilot cloud agent; Cursor cloud agents; Kiro autonomous agent; Factory (Missions); Amp (Orbs, Puck, Spaces); Warp Oz and Factories; OpenHands; Roomote (Jules closing Dec 31) | Assign work from an issue, Slack or Linear; agents run in cloud VMs and open PRs; fleets for teams | **Cloud** (some self-host) · mostly closed (OpenHands, Roomote open) · seats + metered compute ($3-3.50/agent-hour at Warp, enterprise contracts) | Fleets of VMs; orchestrators (Factory Missions, Amp Puck/Spaces, Warp Oz, Devin Bots) | **Slack/Teams/Linear/Jira as triggers**; post results back; Amp Puck posts as you after approval | VM isolation; PR review; autonomy levels; admin policies | High funding (Cognition $48B, Factory $5B) | Parallel workers; Slack presence; Amp's Puck is a lead agent with approved Slack drafts | Pico is personal and local, reads the user's own Slack (not a bot teammates @-mention), drafts in their voice, tracks promises; no per-hour bill | **Medium.** Different buyer (teams, enterprise), but Amp is the closest independent | [Amp Puck](https://ampcode.com/docs/puck/slack-integration), [Factory](https://docs.factory.com/missions/overview), [Warp Oz](https://warp.dev/blog/multi-harness-cloud-agent-orchestration), [Copilot gates](https://docs.github.com/en/copilot/concepts/agents/coding-agent/risks-and-mitigations) |
| **D. CLI / IDE agents** (the workers) | Claude Code CLI, Codex CLI, Cursor editor, Antigravity/Gemini CLI, OpenCode, Cline, Kilo Code, Goose, Crush, Pi, Mistral Vibe, Aider (dormant) | The agent that edits code in one repo, interactively or headless | Local · many open source (OpenCode 231k, Pi 126k, Codex CLI 137k, Gemini CLI 110k) · free with BYOK or bundled in subscriptions | Subagents inside one session; agent teams (Claude, Crush, Cline) | Few (Cline connectors, OpenCode GitHub Action) | Permission modes, allow/ask/deny rules, OS sandboxes (Claude Code, Codex), classifiers | Massive usage (Codex 5M+ weekly; Claude Code $2.5B+ run-rate) | Pico **runs** two of them as workers | Pico is the layer above: what to work on, across repos, and what to show the user | **Low as rivals, high as dependency**: their makers control pico's access and pricing | [Codex security](https://learn.chatgpt.com/docs/agent-approvals-security.md), [Claude permissions](https://code.claude.com/docs/en/permission-modes.md), [OpenCode](https://opencode.ai/), [Claude Code legal](https://code.claude.com/docs/en/legal-and-compliance.md) |
| **E. Personal always-on assistants** | **OpenClaw**, Hermes Agent, NanoClaw, nanobot, ZeroClaw, PicoClaw, NemoClaw, IronClaw; Manus; Claude Duet; Claude Cowork; Gemini Spark / Tasks; Meta Muse; Perplexity Comet; Poke | One agent for your life, reached from chat apps; acts on email, calendar, browser, files; some delegate to coding agents | Open-source "claws" run locally (free + model costs); vendor ones run in **cloud VMs** inside $20-200 plans | Sub-agents; OpenClaw and NanoClaw delegate to Claude Code/Codex; Manus Wide Research | **Chat apps** (WhatsApp, Telegram, iMessage, Slack); email, calendar | OpenClaw: pairing, allowlists, approvals, but sandbox off by default, malicious skills, exposed gateways. Vendors: ask before send/pay/delete; classifiers | Viral (OpenClaw 396k stars, Hermes 269k); vendors launching managed versions (Duet, dots, Muse, Spark) | One lead agent for many things; delegation to coding agents; local (the claws) | Pico is for work and code: cards, decisions, proof, promises. Its safety is in the structure (no acting tools on outside triggers, quarantine, no marketplace, no open ports) where OpenClaw's lives in the app layer | **Medium.** OpenClaw could add cards; Duet could add a Mac app and Claude Code | [OpenClaw](https://github.com/openclaw/openclaw), [ACP](https://docs.openclaw.ai/tools/acp-agents/), [advisories](https://github.com/openclaw/openclaw/security/advisories), [NanoClaw](https://github.com/nanocoai/nanoclaw), [Duet](https://claude.com/product/claude-duet), [Manus 2.0](https://manus.im/en/blog/introducing-manus-2-0) |
| **F. Work, inbox and Slack assistants** | Claude Tag; Slackbot agent + Slack Code; Lindy; Superhuman Go/Mail; Fyxer; Shortwave/Tasklet; Dust; Glean; Notion agents; Microsoft Copilot Autopilot; alfred_; Motion; Cora, Jace, Inbox Zero | Triage the inbox and Slack, draft replies in your voice, follow up, meeting notes; some act as "AI employees" | **Cloud** · closed (Inbox Zero open) · $12-100 per seat | Little (agent stores, sub-agent swarms in Tasklet and Notion) | Email first; Slack second; Teams | Email: **draft-and-approve is standard** (Superhuman, Fyxer, Cora). Slack: some **post as you with no approval** (Dust, Manus). Glean Protect+ flags injections (enterprise add-on) | Big, consolidating (Howie → Google, Fathom → Superhuman); Lindy's margins are negative | Drafts in your voice for approval; follow-ups; commitments (Fyxer, Claude Tag, alfred_) | Pico joins comms **with the coding work** under one lead, drafts the user's *Slack* replies (rare), tracks promises from the user's own messages, quarantines attacks; local | **Medium-low today**: no one joins comms with coding agents. Claude Tag's "follow-ups on what you said you'd do" is the watch item (Team/Enterprise only) | [Claude Tag](https://claude.com/docs/claude-tag/overview), [Superhuman](https://help.superhuman.com/hc/en-us/articles/40144492186515), [Fyxer](https://support.fyxer.com/article/set-up-fyxer-flows), [Dust](https://docs.dust.tt/docs/slack-mcp), [Glean Protect+](https://docs.glean.com/administration/protect/ai-security/introduction) |

### Reading the two tables together

- **Pico is the only product found that is all of these at once:** local, multi-vendor, a lead with cards only, the user's own Slack, and safety enforced in code.
- **Each column has a stronger incumbent:**
  - Group A for the lead agent;
  - Group B for parallel worktrees and breadth;
  - Group F for email drafts;
  - Group E for mindshare.
- **The defensible ground is the overlap of A, B and F, run locally and safely**, for an individual developer or tech lead who already pays for Claude Code and Codex.
