# Vercel capabilities Pico could use

*As of 2026-12-07. Facts come from Vercel's docs and changelog, read that day; links are inline.*

## Headline

- **The biggest win is for Pico's users who ship on Vercel.** Failed builds, preview URLs,
  production alerts, rollbacks and preview comments map straight onto Pico's cards, decisions and
  proof. Most of it needs only the user's `vercel` CLI login, polled the way Pico already polls
  `gh` (`crates/daemon/src/prs.rs`).
- **For Pico itself, two things are worth having:**
  - AI Gateway, as a pay-per-token overflow when every Claude account runs out.
  - Sandbox, for heavy or untrusted work off the Mac.
  Both send data to Vercel, so they're opt-in.
- **Vercel's own agent products are worth watching more than building on:**
  - [Vercel Board](https://vercel.com/docs/board) (experimental, launched 2026-11-18) is a channel-and-task
    board where people and coding agents work together, close to Pico's ground.
  - [Vercel Agent](https://vercel.com/docs/agent) (public beta) reviews PRs and investigates alerts, but
    has no documented API to hand it work.
  Pico should read their output, not depend on them.
- **Not now:** a Marketplace listing (needs 500+ installs or a hosted provider server), Sign in
  with Vercel (API permissions are in private beta), Workflow/eve (TypeScript, for agents hosted on
  Vercel; Pico's lead is Rust with its own durable queue).

## How Pico would talk to Vercel

| Way | What it gives | Fit |
|---|---|---|
| The user's `vercel` CLI login: [`vercel api`](https://vercel.com/docs/cli/api) (like `gh api`), `vercel comments`, `vercel rollback`, `vercel rolling-release` | The whole REST API as the user, no OAuth app of ours | **Use this for the daemon.** Same pattern as `gh`; onboarding finds it with `vercel whoami`. |
| [Vercel MCP](https://vercel.com/docs/agent-resources/vercel-mcp) (`https://mcp.vercel.com`, OAuth, all plans) | About 30 tool groups: deployments, logs, runtime errors, firewall, rollbacks, rolling releases, Toolbar comments, CI, Sandbox, billing | **Use this for workers.** Claude Code and Codex are supported clients. A client not on Vercel's list needs CIMD or Vercel's review, so the daemon shouldn't be its own MCP client. |
| [Account webhooks](https://vercel.com/docs/webhooks) | Push: `deployment.*`, `alerts.triggered`, firewall attack, `budget.reached`, project and env changes, Sandbox sessions | Pro and Enterprise only, 20 per team, and needs a public URL, which Pico doesn't have (the reason Slack uses Socket Mode). Later, through idea 10. |
| [Sign in with Vercel](https://vercel.com/docs/sign-in-with-vercel) or an [integration](https://vercel.com/docs/integrations/create-integration) | OAuth tokens for a user's account | Not yet: API permissions for Sign in with Vercel are in private beta, and both flows exchange the code with a client secret, which a desktop app can't keep. |

## Ranked ideas

Effort: **S** fits patterns Pico already has (the `gh` poll, chips, steps), days. **M** is a new
source or card kind with its scenario tests. **L** is a new runtime.

| # | Idea | Angle | Effort |
|---|---|---|---|
| 1 | Failed deploys become cards with a Fix it step | Users on Vercel | M |
| 2 | Workers get Vercel MCP and the Vercel plugin | Users on Vercel, agents | S |
| 3 | Preview URL and deploy state on cards, as proof and as a wait | Users on Vercel | S |
| 4 | Roll back, promote and rolling-release stages as decisions | Users on Vercel | M |
| 5 | Production alerts, attacks and budgets as P0/P1 cards | Users on Vercel | M |
| 6 | Preview comments become reply cards | Users on Vercel | M |
| 7 | AI Gateway as overflow and backend for the lead and workers | Pico itself, agents | S–M |
| 8 | Vercel Agent's reviews and investigations folded into cards | Agents | S |
| 9 | Sandbox for heavy or untrusted work off the Mac | Pico itself, agents | S, then L |
| 10 | A small relay on Vercel so webhooks reach Pico | Pico itself | M |
| 11 | Vercel Board as a source and a place to post | Agents | M |

### 1. Failed deploys become cards with a Fix it step

- **What:** the daemon asks Vercel every few minutes for new deployments in an error state, only
  for projects whose Git repo is one of the user's Pico projects. It uses
  [`GET /v7/deployments`](https://vercel.com/docs/rest-api/deployments/list-deployments), which
  filters by `state`, `since`, `branch`, `sha` and `target`, through `vercel api`.
- **Pico UX:** "Preview build failed on PR #43 (lenstica): type error in `app/page.tsx`". Its
  steps: **Fix it** (a worker that starts with the build log), **Redeploy**, **Ignore**.
  - A failed production deploy is P1; a failed preview is P2.
  - The card merges with the PR's card, so it's one card per thing.
  - It goes away by itself when a later deploy of the same branch is ready.
  - [Vercel CI](https://vercel.com/docs/ci) (beta) failures already reach PRs as GitHub checks;
    the fix worker reads their logs through MCP.
- **Why first:** this is build-order step 6 ("Monitoring input"), with Vercel as the first source
  next to Better Stack.

### 2. Workers get Vercel MCP and the Vercel plugin

- **What:** workers run `claude` headless with the user's MCP servers. Onboarding finds Vercel MCP
  in `~/.claude.json` and offers to add it if missing (`vercel mcp --clients "Claude Code"`), plus
  the [Vercel plugin](https://vercel.com/docs/agent-resources) (`npx plugins add
  vercel/vercel-plugin`) for its skills.
- **Pico UX:** "why is prod 500ing?", "fix the failed deploy", "add the Stripe key to preview" and
  "check the preview on mobile" all just work.
  - Workers read protected previews with `vercel curl`.
  - MCP writes that need a human come back as `requires_user_action` with a dashboard link, which
    becomes a decision card.
  - The lead keeps no MCP, as designed.
  - To check: whether `setting_sources = "project"` still loads the user's MCP servers for workers.
- **Why so high:** it costs almost nothing and makes ideas 1, 4 and 5 actually fixable.

### 3. Preview URL and deploy state on cards, as proof and as a wait

- **What:** a new ref kind, a deployment, shown as a chip (Building, Ready, Error) with the
  preview's link.
  - It's matched to a card's PR by branch and commit (`/v7/deployments?branch=…&sha=…`).
  - Without a Vercel login, the same comes from the GitHub deployment statuses the Vercel GitHub
    app posts, through `gh`.
- **Pico UX:**
  - "Done" with a Ready preview counts as proof.
  - "Tell me when the preview is up" becomes an `after` wait, not polling by a worker. The card
    arrives with the URL, which opens on the phone.

### 4. Roll back, promote and rolling-release stages as decisions

- **What:** these act on production, so they only ever run on the user's tap (Pico's
  acting-tools rule):
  - [instant rollback](https://vercel.com/docs/cli/rollback) and promote;
  - [rolling releases](https://vercel.com/docs/rolling-releases/rolling-release-deployment) with
    manual approval (`vercel rolling-release approve`, or
    [the REST call](https://vercel.com/docs/rest-api/rolling-release/update-the-active-rolling-release-to-the-next-stage-for-a-project)).
- **Pico UX:**
  - "Errors on prod are up 8× since the deploy 12 minutes ago. Roll back to the previous one?"
    Options: Roll back (undoable: promote again), Investigate first, Leave it. Pico recommends one.
  - "Stage 1 (10%) has been healthy for 30 minutes. Go to 100%?"
- **Status:** [rolling releases](https://vercel.com/docs/rolling-releases) have been GA since June 2025.

### 5. Production alerts, attacks and budgets as P0/P1 cards

- **What:**
  - [Alerts](https://vercel.com/docs/alerts) (Pro and Enterprise; most monitors need Observability
    Plus) catch error anomalies (a route's 5xx against its 24-hour baseline), usage anomalies and
    firewall anomalies. They arrive as
    [`alerts.triggered`](https://vercel.com/docs/webhooks/webhooks-api) with a severity of `low`,
    `medium`, `high` or `critical`.
  - The firewall's "Attack Detected" event (the MCP's `get_active_attack_status` can be polled).
  - [Spend budgets](https://vercel.com/docs/spend-management) send `budget.reached` at 50, 75 and
    100%.
- **Pico UX:**
  - An attack, or `critical`, is P0 and pushes now.
  - A `high` error anomaly is P1 with Investigate (a worker using `get_runtime_errors` and logs)
    and Roll back (idea 4).
  - A budget at 75% is a P2 card with "what's driving it".
- **The catch:** these are mostly webhook-only. Before idea 10, poll what can be polled (attack
  status, `vercel billing budgets alerts`) or show them only through idea 8.

### 6. Preview comments become reply cards

- **What:** teammates comment on previews with the Vercel Toolbar (all plans). There's no webhook
  for new comments, so Pico polls
  [`vercel comments list --json`](https://vercel.com/docs/cli/comments) (unresolved, per branch).
- **Pico UX:** "Anna on the preview of PR #43: the button overlaps on mobile".
  - The card offers a drafted reply and a **Fix it** step, and merges with the PR's card.
  - Once the fix deploys, Pico offers to resolve the thread (`vercel comments resolve … --message
    'Fixed in …'`), sent only on the user's tap, like Slack drafts.

### 7. AI Gateway as overflow and backend for the lead and workers

- **What:** [AI Gateway](https://vercel.com/docs/ai-gateway) has been
  [GA since 2025](https://vercel.com/changelog/ai-gateway-is-now-generally-available).
  - It offers an [Anthropic Messages API](https://vercel.com/docs/ai-gateway/sdks-and-apis/anthropic-messages-api)
    endpoint.
  - [Claude Code runs through it](https://vercel.com/docs/ai-gateway/coding-agents/claude-code)
    with `ANTHROPIC_BASE_URL=https://ai-gateway.vercel.sh/claude-code`, `ANTHROPIC_AUTH_TOKEN`,
    and an empty `ANTHROPIC_API_KEY`.
- **Pico UX:**
  - When every Claude account is out of usage (Pico already moves sessions between accounts), a
    decision: "Both Claude accounts are out until 3 pm. Continue on AI Gateway, pay per token, with
    a $20 cap?"
  - [Budgets](https://vercel.com/docs/ai-gateway/observability-and-spend/budgets) per key or project
    return HTTP 402 when spent, so cost can't run away. Spend per task shows on its card.
  - Provider fallbacks keep the lead up when Anthropic is down.
  - Cheap fast models serve the planned whole-prompt suggestions.
- **Pricing:** [no markup on tokens](https://vercel.com/docs/ai-gateway/pricing); bring-your-own-key
  is free unless fallback to Vercel's keys is off.
  [Zero data retention](https://vercel.com/docs/ai-gateway/security-and-compliance/zdr) is free per
  request, or $0.10 per 1,000 requests team-wide. Claude Fable models are not ZDR on any provider.
  Gateway logs don't keep prompts.
- **Effort:** S for workers (env vars on a new account kind), M for `[lead] via = "gateway"` and the
  budget UI.

### 8. Vercel Agent's reviews and investigations folded into cards

- **What:** [Vercel Agent](https://vercel.com/docs/agent) is in public beta on Pro and Enterprise.
  - [Code Review](https://vercel.com/docs/agent/pr-review) posts GitHub review comments on PRs.
  - [Investigations](https://vercel.com/docs/agent/investigation) run on medium and high anomaly
    alerts. Only a finished investigation can mark an alert `critical`.
  - Pricing is [tokens at cost plus $0.25 per million](https://vercel.com/docs/agent/pricing).
  - There's no documented API to give it work, so it isn't a worker type.
- **Pico UX:**
  - The PR's card says "Vercel Agent found 2 issues" (read through `gh`, which Pico already polls)
    with a **Fix with a worker** step.
  - An alert raised to `critical` becomes P0, linking the investigation.

### 9. Sandbox for heavy or untrusted work off the Mac

- **What:** [Vercel Sandbox](https://vercel.com/docs/sandbox) runs Firecracker microVMs, and has
  been [GA since early 2026](https://vercel.com/changelog/vercel-sandboxes-ga).
  - It can be driven from a Mac with an access token.
  - Persistent sandboxes, snapshots and
    [Drives](https://vercel.com/changelog/vercel-drives-is-now-generally-available) (GA) keep state.
- **Step one (S):** a worker may offload a full test suite or build to a Sandbox with the `vercel
  sandbox` CLI when the Mac is busy, offered as a step with its cost.
- **Step two (L):** cloud workers, each in its own microVM with the repo cloned.
  - That isolates workers for free (today two workers in one repo can collide) and lets
    untrusted code run safely, like "try the script in this Slack message", which fits Pico's
    safety story.
  - Vercel's [Claude Code harness](https://vercel.com/docs/agent-harnesses/claude-code)
    (experimental) runs Claude Code in a Sandbox with model calls through AI Gateway. So a cloud
    worker pays per token instead of using the user's subscription.
- **Pricing and limits** ([page](https://vercel.com/docs/sandbox/pricing)):
  - Pro: $0.128 per active CPU-hour and $0.0212 per GB-hour of memory.
  - Sessions last up to 24 h on Pro and 45 min on Hobby.
  - Up to 10,000 sandboxes at once on Pro, 10 on Hobby.

### 10. A small relay on Vercel so webhooks reach Pico

- **What:** a function deployed to the user's own Vercel account receives webhooks: Vercel's
  (checked with `x-vercel-signature`, an HMAC-SHA1 of the body), GitHub's and Better Stack's. It
  puts them on a [Vercel Queue](https://vercel.com/docs/queues/poll-mode) (public beta), which the
  daemon pulls in poll mode.
  - The docs name off-platform consumers as a use for poll mode.
  - Auth is a Vercel OIDC token, which the CLI can refresh; to check.
- **Pico UX:** deploy and alert cards arrive in seconds instead of minutes, and ideas 5 and 6 stop
  needing polls.
- **Cost:** a hosted piece that only event metadata passes through. Keep it optional, and build it
  only once polling isn't enough.

### 11. Vercel Board as a source and a place to post

- **What:** [Board](https://vercel.com/docs/board) is experimental, free for now, US-stored, and
  [launched 2026-11-18](https://vercel.com/changelog/vercel-board-is-now-available).
  - It has channels, threads and tasks for people and coding agents.
  - Agents claim tasks (`vercel board tasks claim --ready`), wait for mentions and schedule
    messages ([CLI](https://vercel.com/docs/board/cli-reference), [SDK](https://vercel.com/docs/board/sdk)).
  - It syncs with Slack, GitHub and Linear.
  - It can [run on your own Postgres](https://vercel.com/changelog/bring-your-own-backend-for-vercel-board).
- **Pico UX:**
  - A Board mention or a task left for agents becomes a card, like a Slack mention.
  - Pico's workers can claim Board tasks and post their proof back.
  - "Post to Board" becomes another place drafts can go.
- **Also:** add Board to the competitive landscape. It's Vercel building the people-and-agents
  layer, cloud and team-first. Don't build deeply on it while it's experimental.

## Considered, not now

- **A Vercel Marketplace listing.**
  - The [categories](https://vercel.com/docs/integrations/create-integration/submit-integration)
    include Agents, Code Review and DevTools. Listed today: CodeRabbit, cubic, Sourcery, Corridor.
  - A connectable account integration isn't in the Marketplace. The public Integrations page needs
    500+ active installs.
  - A native integration needs a server implementing the Marketplace Provider API, with billing
    through Vercel ([docs](https://vercel.com/docs/integrations/create-integration)).
  - A local, single-user alpha fits neither. Revisit once Pico has a hosted part and users.
- **Sign in with Vercel / Vercel Connect.**
  - Sign in with Vercel's API permissions are in private beta, and its token exchange uses a
    client secret.
  - [Connect](https://vercel.com/docs/connect) brokers third-party tokens for apps on Vercel
    ($3 per 1,000 token requests on Pro).
  - The `vercel` CLI login covers Pico's needs.
- **Workflow SDK, eve, agent harnesses.**
  - [Workflow](https://vercel.com/docs/workflow) is durable TypeScript workflows, open source and
    runnable elsewhere with a Postgres "World".
  - [eve](https://vercel.com/changelog/eve-is-now-generally-available) is an agent framework, GA
    since 2026-11-17.
  - [Agent harnesses](https://vercel.com/docs/agent-harnesses) (beta) run Pi, OpenCode, Claude Code
    and Codex durably.
  - All are for agents hosted on Vercel. Pico's lead is Rust with its own store and restart test,
    so they're the wrong layer, except as the runtime for idea 9's cloud workers.
- **v0 Platform API as a "mock up the UI" worker.**
  - [It](https://v0.app/docs/api/platform) creates chats, projects and deployments from a prompt.
  - Status and pricing aren't published, and there are quotas.
  - Later, if users ask for it.
- **Agent Runs** ([beta](https://vercel.com/docs/agent-harnesses/observability)) traces for users'
  own agents on Vercel: niche until a user runs agents there.

## Open questions

- Do workers launched with `setting_sources = "project"` still get the user's MCP servers
  (needed for idea 2)?
- Can a desktop app use Sign in with Vercel as a public client (PKCE, no secret, loopback
  redirect)? Ask Vercel before building any OAuth.
- The exact dot-name of the firewall "Attack Detected" webhook event (it wasn't in the API
  reference we read).

## How this was made

- Pico's side comes from `README.md`, `docs/design.md`, `crates/daemon/src/prs.rs`,
  `crates/core/src/later.rs` and `crates/agents/src/claude.rs`.
- Vercel's side comes from vercel.com/docs pages and changelog entries read on 2026-12-07, and the
  Vercel MCP server's own tool list.
- Prices are Pro-plan list prices and vary by region. "Beta", "experimental" and "GA" are as
  Vercel labels them.
