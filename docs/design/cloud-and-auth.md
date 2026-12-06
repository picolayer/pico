# pico in the cloud, and how it signs in there

**Status:** proposal, 2026-12-05. Nothing here is built, and no cloud resources or credentials
were touched to write it. It builds on two other plans:
[scoped worker permissions](worker-permissions.md) (PR #5, "the permissions plan" below) and the
worktree-per-worker plan (drafted for `docs/design.md`, "the worktree plan" below).

Today pico is one Mac: the daemon, the lead, every worker, and every sign-in they use. This is
about running parts of it elsewhere, on long-running hosts (AWS: EC2, ECS/Fargate, Lambda) and
on short-lived CI runners (GitHub Actions), and about how those parts get the access the Mac has
today without copying your sign-ins around.

---

## In short

- **Move workers before the lead.** Repo work on GitHub Actions first, then AWS hosts for what
  Actions does badly. The lead, the store, the phone link and anything Mac-only stay on the Mac
  until there's evidence the Mac sleeping is what holds work up.
- **Never copy the Mac's sign-ins to the cloud.** No SSO caches, keychain exports or refresh
  tokens on a runner. Cloud parts get their own identities: GitHub's OIDC token, ECS task roles,
  a GitHub App, and Claude through Anthropic's workload identity federation or Bedrock.
- **One broker mints everything, short and scoped.** The permissions plan's `pico cred` becomes
  the only way any worker, local or remote, gets a credential: per task, per grant, minutes to an
  hour. Workers never learn where they run.
- **Fix the AWS sign-in pain now, on the Mac.** Renew with a device code you can finish on the
  phone, warn before expiry instead of after, and stop needing *your* session for routine
  read-only work.
- **The Claude login is the hard part, not AWS.** Your subscription login lives in the Mac's
  keychain, the claude.ai connectors (GitHub, Better Stack, Notion, Drive) ride on it, and
  Anthropic's terms keep it to ordinary, individual use. Cloud workers should use API billing
  without a stored key: Anthropic's new workload identity federation trades GitHub's OIDC token
  for a short-lived Claude token; Bedrock does the same through AWS roles. A one-year
  `claude setup-token` token is fine for trying it on your own repos. Either way the connectors
  have to become explicit MCP servers.

| Stage | What | Effort | Needs you for |
|---|---|---|---|
| 0 | Renew AWS sign-ins from the phone (device code), warn before expiry; the permissions plan's Phase 1 (worker token) | 2–4 days | Raising the Identity Center session length (an admin setting) |
| 1 | `pico cred`: GitHub App tokens and down-scoped AWS sessions per task, on the Mac | 1–2 weeks | Creating the GitHub App; IAM roles in each account |
| 2 | Workers as GitHub Actions jobs, dispatched by the lead, results read back | ~1 week | A Claude credential for runners; OIDC roles |
| 3 | Workers on AWS (Fargate tasks or a worker host), reached over Tailscale | 2–3 weeks | An AWS account for pico, a tailnet tag |
| 4 | Lead in the cloud, the Mac as a node for Mac-only work | 4–6 weeks | Only if Stage 2–3 data says the Mac is the bottleneck |

---

## 1. What pico signs in with today

Read from the code on `main` (`aca83a9`). "Workers can read it" means a worker process, which
runs as you and inherits the daemon's environment (`crates/agents/src/claude.rs:42` removes only
a few Claude Code variables), can get at it without asking anyone.

| # | Credential | Used by | Where it lives | Lifetime and refresh | Workers can read it |
|---|---|---|---|---|---|
| 1 | **Claude Code login** (your Claude subscription, OAuth), one per account folder: `~/.claude`, and every `~/.claude-*` you logged in with `CLAUDE_CONFIG_DIR` | The lead (`[lead] via = auto` picks `claude -p` when there's no API key, `crates/daemon/src/main.rs:600`), the decision chat, every Claude worker (`ClaudeBackend`, one per account, `main.rs:638`) | macOS Keychain, written by Claude Code; account name and id in each folder's `.claude.json` (`oauthAccount`, read by `crates/core/src/config.rs:77`). On Linux, `~/.claude/.credentials.json` (mode 0600), also the macOS fallback when the keychain can't be written ([auth][cc-auth]) | Claude Code refreshes the access token itself from a refresh token; you `/login` again only when that fails | They run `claude` themselves, so they use it; reading the raw secret goes through the keychain |
| 2 | **Anthropic API key** (`ANTHROPIC_API_KEY` or `ANTHROPIC_AUTH_TOKEN`), or an `ant` CLI login | The lead when `[lead] via = "api"`, or `auto` with a key set (`crates/core/src/model.rs:719`). Also, silently, every Claude worker: under `-p`, Claude Code prefers either variable over your subscription login ([precedence][cc-auth]), and workers inherit the daemon's environment | The daemon's environment; `ant auth print-credentials` for the `ant` login, refetched on a 401 (`model.rs:839`) | Static key; `ant` tokens expire and are refetched | Yes: workers inherit the environment |
| 3 | **Codex login** (ChatGPT account or API key) | Codex workers (`CodexBackend`, `CODEX_HOME` per account) | `$CODEX_HOME/auth.json` | Codex refreshes it | Yes: a file in your home folder |
| 4 | **GitHub, through `gh`** (your OAuth token from `gh auth login`) | The PR and issue sync every 3 minutes (`gh api`, `crates/daemon/src/prs.rs:135`); workers (`gh pr create`, `gh api`) | macOS Keychain (`~/.config/gh/hosts.yml` holds only the user and `git_protocol: https`) | Doesn't expire until revoked | Yes: `gh auth token` prints it |
| 5 | **GitHub, through git** (pushes over HTTPS) | Workers pushing branches | The `osxkeychain` credential helper (the remote is `https://github.com/…`) | Doesn't expire until revoked | Yes: `git credential fill` returns it |
| 6 | **AWS**: profiles in `~/.aws/config` that sign in through IAM Identity Center (`sso_session`) or the console (`login_session`) | Workers running `aws` and the AWS MCP plugin; the sign-in check (`crates/daemon/src/signin.rs`) | `~/.aws/config` and the CLI's token caches under `~/.aws/` | Identity Center: the portal session (8 hours unless an admin sets 15 minutes to 90 days), whose hourly access token the CLI refreshes; role credentials (1–12 hours) are minted from it ([Identity Center][idc-session], [SSO concepts][sso-concepts]). Console login (`aws login`): 15-minute credentials refreshed for up to 12 hours ([login][aws-login]). pico checks every 15 minutes (`aws sts get-caller-identity`) and puts up **"AWS sign-in expired: <profile>"**, whose "Sign in again" runs `aws sso login` and opens a browser **on the Mac** | Yes: they inherit `AWS_PROFILE` and can read `~/.aws`, so each worker has your whole permission set |
| 7 | **Slack**: your user token (`xoxp-`, posts as you) and the app-level token (`xapp-`, Socket Mode) | The Slack watcher and sender in the daemon (`crates/slack`) | `pico/slack.json`, mode 0600 (`pico slack connect`, `main.rs:200`) | Don't expire (rotation is off) | Yes: same user, same file (the permissions plan's §1 gap) |
| 8 | **pico's API token** | The CLI, the desktop app, the browser; and every worker's `pico slack …` | `pico/token`, mode 0600, or `$PICO_TOKEN` (`crates/home/src/lib.rs:139`) | Never expires | Yes, and it can answer decisions and post as you (the permissions plan's §1 gap) |
| 9 | **Phone tokens** (`mp_…`, one per linked phone) | The iPhone app, over Tailscale | Hashed (SHA-256) in `pico/devices.json`; the phone keeps its own in its Keychain, this device only (`phone/Pico/Model/Link.swift`) | Until you unlink the phone | They can read the hashes, which are useless |
| 10 | **Tailscale**: the Mac's node | The phone reaching the Mac (`crates/daemon/src/links.rs`) | The Tailscale app | Node key expiry per your tailnet's settings | No |
| 11 | **Apple push key** (`.p8`, ES256), production and sandbox | Notifications to phones; a provider JWT is signed every 50 minutes (`crates/daemon/src/push.rs:33`) | `pico/push/*.json`, mode 0600 (`pico push key`) | The key doesn't expire; revoked in the Apple developer account | Yes: same user |
| 12 | **MCP servers in your Claude Code settings**, which workers load because they run with your settings | Workers | claude.ai connectors (GitHub, Better Stack, Notion, Google Drive, Meetings): OAuth held by Anthropic, tied to login #1. Local servers in `~/.claude.json`: one with a static bearer token in a header (plain text), one reached through a secret link, one using its own CLI's login, two local-only (`127.0.0.1`), plus plugins (the AWS MCP uses profile #6) | Per server | They call them as tools; the static token is plain text in a file they can read |
| 13 | **CI secrets** | `release.yml`: signing certificate and App Store Connect key (`MAC_CERT_P12`, `ASC_KEY_P8`); `GITHUB_TOKEN` with `contents: write` | GitHub repository secrets | Static | Not local workers; any workflow in the repo with access to secrets |
| — | The store | — | `pico/pico.db`, a local Turso (SQLite format) file: no credential | — | Yes, a file |

**Better Stack** has no sign-in of pico's own: it reaches workers only as a claude.ai connector
(row 12), so it comes and goes with the Claude login.

What this adds up to:

- **Everything is ambient.** One OS user, one set of sign-ins, and every worker inherits all of
  them. The permissions plan fixes this on the Mac; the cloud makes it impossible to ignore.
- **Setting an API key for the lead moves the workers' billing too.** Because of the precedence
  above, `ANTHROPIC_API_KEY` in the daemon's environment makes every `claude -p` worker bill the
  API instead of your subscription. Workers should get an explicit, scrubbed environment (Stage 1).
- **Only one sign-in expires in a way you notice: AWS.** Everything else (GitHub, Slack, the API
  token, the push key) never expires. That's why AWS hurts, and it's also the bigger risk going
  unseen.
- **None of it is portable as is, mostly on purpose.** Keychain items don't leave the Mac. The
  files would, which is the problem.

---

## 2. Where pico could run

### 2.1 The shapes

```mermaid
flowchart LR
  subgraph A["A · today"]
    A1[Mac: daemon + lead + workers]
  end
  subgraph B["B · Mac lead, cloud workers"]
    B1[Mac: daemon + lead] -->|dispatch, worker token| B2[Actions jobs / Fargate tasks]
  end
  subgraph C["C · GitHub-native workers"]
    C1[issue / PR comment / dispatch] --> C2[Actions job runs a worker] -->|PR, comment, report| C3[pico's PR sync]
  end
  subgraph D["D · cloud lead"]
    D1[Cloud: daemon + lead + workers] <-->|tailnet| D2[Mac node: use_mac, local repos]
  end
```

| Shape | Runs where | Compute cost (rough, monthly) | Latency | State | The phone | Mac-only work |
|---|---|---|---|---|---|---|
| **A. All on the Mac** (today) | Everything local | $0 | Best: a worker starts in ~15 s | One SQLite file, sessions in `~/.claude/projects` | Over Tailscale to the Mac | All works |
| **B. Mac lead, cloud workers** | Lead, store, Slack, phone link on the Mac; some workers on Actions or AWS | Per task: a 30-minute turn is ~$0.18 on a 2-core Linux Actions runner, ~$0.06 on a 1 vCPU / 2 GB Fargate task; cents to a few dollars a day | +30–90 s to start a remote worker | Lead state stays put; remote sessions and checkouts must be saved per turn (§2.3) | Unchanged | Works: those tasks just stay local |
| **C. Workers as Actions jobs, triggered by GitHub** | A workflow in each repo, started by `@pico` in an issue or PR comment, a label, or `workflow_dispatch` | Actions minutes only | Event to start: under a minute | Nothing to persist: the PR is the state | Sees results through the PR sync and cards | n/a |
| **D. Cloud lead + Mac node** | Daemon, lead, store, workers on one small host; the Mac runs `pico node` for Mac-only work | ~$25–50 for the host (a t4g.medium or t4g.large), plus workers | Lead is up while the Mac sleeps; Mac-only tasks wait for the Mac | The store moves (§2.4); the API becomes a network service | Links to the cloud host over the same tailnet | Through the node, when the Mac is awake |
| **E. Hybrid** (B + C + later D) | The lead places each task where it can run (§2.5) | Pay per use | Best of each | As above | As above | As above |

Compute is the small number. Prices, us-east-1 and GitHub's list, December 2026: Linux Actions
runners $0.006/minute for 2 cores ([runner pricing][gh-pricing], cut up to 39% on 2026-01-01);
Fargate $0.04048 per vCPU-hour and $0.004445 per GB-hour on x86, ~20% less on ARM
([Fargate][fargate-pricing]); a t4g.medium $0.0336/hour ([EC2][ec2-pricing]). A worker turn on a
subscription costs nothing extra; on API billing, a typical task's tokens cost one to two
orders of magnitude more than its compute. So the choice turns on availability, isolation and
credentials, not hosting cost. macOS runners ($0.062/minute) are ten times Linux and only worth
it for Xcode work.

**Lambda** fits none of the worker shapes: even at its new 30-minute limit
([Lambda limits][lambda-limits]) a turn can run longer, and there's no persistent checkout. It's
fine for glue (receiving a webhook and dispatching), but pico needs no webhook today: Slack
comes over Socket Mode and GitHub by polling.

### 2.2 How a remote worker talks to the lead

Workers speak stream-json over stdio today (`crates/agents`). Three ways to carry that, from
least to most work:

1. **Batch, per turn (Actions).** The lead dispatches a job with the task's brief; the job runs
   one turn (`claude -p … --json-schema`) and uploads the report, the session file and the
   task folder as artifacts; the lead polls the run (as `prs.rs` already polls PRs) and reads
   the report. No live events, no inbound connection to the Mac. Permission asks can't be held
   for minutes, so the job runs with a fixed, pre-granted scope (§4.1), and anything outside
   it ends the turn `needs_decision`. Your answer dispatches a new job that resumes the session.
   That's design.md's "nothing sits blocked waiting", applied literally. One turn per job
   also keeps well inside a job's 6-hour limit on GitHub's runners ([limits][gh-limits]).
2. **Stdio over the tailnet (a worker host).** The backend's program becomes `tailscale ssh
   pico-worker-1 -- claude …` instead of `claude …`. Nothing else in `crates/agents` changes:
   live events, `can_use_tool`, interrupts. Tailscale SSH means no SSH keys to manage: who may
   connect is a tailnet ACL. (SSM Session Manager or ECS Exec do the same with IAM instead of the
   tailnet, [Session Manager][ssm-session], [ECS Exec][ecs-exec].) This wants an EC2 host:
   Tailscale in containers runs in userspace mode ([userspace][ts-userspace]), where taking
   inbound connections on Fargate isn't documented. The catch: the pipe dies when the Mac sleeps
   or drops off the network, and the worker with it.
3. **A worker shim (`pico worker`).** A small process on the remote side runs the agent locally
   there, writes its events to disk, and talks to the lead over HTTPS on the tailnet with its
   worker token (`/v1/worker/*` from the permissions plan). It survives the lead going away and
   reattaches, and since it only connects out, it works on Fargate too. This is the one shape D
   needs anyway.

Recommendation: 1 for Stage 2, 2 to try Stage 3 cheaply, 3 once it proves worth it.

### 2.3 Sessions, worktrees and outputs off the Mac

- **Sessions.** Resuming a worker (`--resume`) needs Claude Code's session file, which it keeps
  under `~/.claude/projects/<cwd>/`. The worktree plan already keeps a task's path fixed so
  resume works. Remote runners do the same: a fixed path per task (`/work/<task-id>`), the
  session file saved with the task after every turn (an artifact, or S3) and put back before the
  next `--resume`. Short-lived work (design.md) makes most tasks not need this; it matters for
  `needs_decision` → answer → resume.
- **Worktrees.** On a runner, the checkout *is* the task's worktree. Its branch
  (`pico/<id>-<slug>`, the worktree plan's naming) is pushed after every turn, WIP commits
  included, so the next runner continues where the last stopped. Landing rules (`pr`, `direct`,
  `keep`) don't change; `direct` landing stays on the Mac, because it touches your checkout.
- **The task folder** (`$PICO_WORK`) is uploaded with the report and lands in `work/<id>` on
  the Mac, so artifacts on cards keep working.
- **Build caches.** A fresh runner builds cold; for Rust that's minutes. `actions/cache` on
  Actions, `sccache` with an S3 bucket on AWS.
- **Usage windows.** Cloud workers on your subscription share its 5-hour and weekly windows with
  everything local. Moving work to the cloud adds parallelism, not capacity; Settings → Usage
  must count remote turns too (they report the same events).

### 2.4 State, if the lead moves (shape D)

- **The store** is one SQLite-format file, written all the time. It wants a real disk: an EC2
  instance with an EBS volume, backed up to S3 (snapshots, or Litestream-style WAL shipping).
  Fargate's disk is gone with the task, and SQLite on a network file system (EFS) is asking for
  locking trouble. Turso's cloud with an embedded replica would also work, but adds a database
  token (one more secret) and pico's store is pre-1.0 on Turso already.
- **The API becomes a network service.** Today the API token is safe-ish because the API
  listens on localhost. A cloud lead listens on the tailnet only (as the phone link already
  does), and the Mac becomes one more linked device with its own token, like a phone.
- **The phone** links the same way (a code with the host's tailnet address). Nothing public.
- **Push** keeps going straight to Apple; the key moves to the secrets store (§3.7).
- **Slack** Socket Mode is an outbound WebSocket, so it works from anywhere (§3.5).

### 2.5 What can't leave the Mac

- `use_mac` (open and quit apps, open files and pages), the island, desktop notifications, the
  planned screen and browser control, the browser extension, Calendar and Reminders.
- Your checkouts with uncommitted work, and `yours` tasks from the worktree plan.
- Local-only tools: MCP servers on `127.0.0.1`, Xcode and the iOS Simulator (macOS runners can
  build, but not your devices).
- Your past sessions (`~/.claude/projects`), which the session index reads.

So the lead needs a **placement rule**, by code, not model: a task that names Mac-only
capabilities, `yours` checkouts or local paths runs on the Mac; repo-only work with a GitHub
remote may run on Actions; long or AWS-heavy work may run on an AWS worker. When the Mac is
needed and asleep (shape D), the task waits with a card ("waiting for your Mac"), the way work
waits for usage today.

---

## 3. Credentials, one by one

The rules, in order:

1. **Don't copy the Mac's sign-ins anywhere.** No `~/.aws/sso/cache`, no keychain exports, no
   `~/.claude` credentials, no `gh` token in a repository secret.
2. **Use the platform's own identity where there is one**: GitHub's OIDC token in Actions, the
   task role on ECS, the instance profile on EC2.
3. **Mint per task, short and scoped**, through `pico cred` (the permissions plan, §5.1). The
   cloud adds backends, not a new design.
4. **The few static secrets left live in one store**, read by the lead (or the broker) only, never
   by a worker.
5. **What has to expire comes back to you as a card you can finish from the phone** (§3.10).

### 3.1 Claude (the lead and the workers)

The options, for a host that isn't your Mac:

| Option | What it is | Fits | Watch out |
|---|---|---|---|
| **Workload identity federation** (`ANTHROPIC_FEDERATION_RULE_ID` + `ANTHROPIC_ORGANIZATION_ID`) | New: the runner's OIDC token (GitHub Actions' included) is exchanged for a short-lived Anthropic token tied to a service account; at most an hour by default ([WIF][anth-wif]). Claude Code and the GitHub Action both take it | Actions workers: **no Anthropic secret stored anywhere**, billed to an API workspace | API billing, not your subscription. A federation rule per repo or environment, set up once in the Console |
| **Bedrock** (`CLAUDE_CODE_USE_BEDROCK=1`) | Claude through your AWS account, with the ordinary AWS credential chain ([Bedrock][cc-bedrock]) | AWS hosts, where the task role already exists: again no Anthropic secret | Model access turned on per account and region; no WebSearch tool on Bedrock; the lead's API path (`model.rs`) would need a Bedrock client |
| **`CLAUDE_CODE_OAUTH_TOKEN`** from `claude setup-token` | A one-year OAuth token for your subscription, printed once and never saved ([auth][cc-auth]); the GitHub Action takes it as `claude_code_oauth_token` | Your own workers, for you alone | A static bearer for your whole subscription. The Action's docs say it's tied to whoever made it and suggest an API key for secrets shared across repos ([Actions][cc-actions]). Ignored under `--bare` |
| **`ANTHROPIC_API_KEY`** | A Console key, billed per token | Where neither federation nor Bedrock fits | Static: one key per environment, in its own workspace, with a spend limit |
| Copying the keychain item or `.credentials.json` | — | Nothing | Copies your refresh token to a second machine. If it rotates on use, two machines refreshing it log each other out; and either can be stolen |

**What Anthropic's terms say about the subscription.** The OAuth login "is intended exclusively for
purchasers of Claude Free, Pro, Max, Ultra, Team, and Enterprise subscription plans and is designed
to support ordinary use of Claude Code and other native Anthropic applications"; third parties
may not "route requests through Free, Pro, Max, or Ultra plan credentials on behalf of their
users"; what's allowed includes "an end user… signing in to the unmodified Claude Code binary with
their own Claude subscription, including where a platform hosts Claude Code"; and the advertised
limits "assume ordinary, individual usage" ([legal and compliance][cc-legal]). The Agent SDK page
says the same for products ([SDK][cc-sdk]), and the Consumer Terms bar automated access except
through an API key "or where we otherwise explicitly permit it" ([terms][consumer-terms]).
pico on your own Mac, running the unmodified `claude` with your own login, is the allowed case.
Your own Actions jobs with your own `setup-token` token are what `setup-token` exists for. A
pico that runs work for anyone else, or a fleet of parallel cloud workers on one Max plan, is
where API billing (federation, Bedrock or a key) is the safe reading. This is a reading of the
pages, not legal advice.

Two things decide it more than security does:

- **The connectors ride on the login.** The claude.ai connectors workers use today (GitHub, Better
  Stack, Notion, Drive) come from your claude.ai account. With an API key or Bedrock they're
  gone, and each must become an explicit MCP server with its own token in the per-task MCP
  config (the permissions plan's `--strict-mcp-config`). Whether they load with a
  `setup-token` token in a headless run is worth one test before Stage 2.
- **Who it's for.** For you alone, the `setup-token` token is the documented path and costs
  nothing extra. The moment pico runs work for someone else, it's federation, Bedrock or a key.

**Keep the raw key out of the worker.** Whatever the credential, the worker process shouldn't
hold it: anything in a worker's container can be read and sent out, credentials included, as
Claude Code's own devcontainer page warns ([devcontainer][cc-devcontainer]). Point Claude Code at
a small proxy (`ANTHROPIC_BASE_URL`) that runs next to the worker but outside its sandbox: the
worker holds a per-task token for the proxy; the proxy holds the real credential, enforces a
per-task budget and logs usage per task. OpenAI's own Codex Action does exactly this with a
Responses API proxy ([codex-action][codex-action]). Claude Code's `apiKeyHelper` (rerun every 5
minutes by default, [settings][cc-settings]) is the simpler fallback, but the key then sits in the
worker's memory and the worker's Bash can run the helper too.

**The lead** in the cloud uses the API path it already has (`LeadVia::Api`) with a key from the
secrets store, or Bedrock once `model.rs` speaks it.

### 3.2 Codex

Same shape as Claude. A ChatGPT login lives in `$CODEX_HOME/auth.json` (or the OS keyring) and is
meant for a person's machine; OpenAI's docs say "the right way to authenticate automation is with
an API key", with a seeded `auth.json` only on trusted private runners, one machine at a time
([CI auth][codex-ci]). For runners: OpenAI's workload identity federation (GitHub OIDC to a
short-lived API token; in beta for Codex, [WIF][openai-wif]), else an API key behind the proxy,
set only on the `codex` invocation, never job-wide ([non-interactive][codex-noninteractive]).
`codex login --device-auth` (beta, enabled in ChatGPT settings first, [auth][codex-auth]) is the
phone-friendly re-auth for a ChatGPT login on a headless host. Codex workers run `codex exec`,
which can't ask for permission, so the permissions plan limits them to `investigate` and `fix`;
remote Codex workers inherit that.

### 3.3 GitHub (gh, git, the PR sync)

**A pico GitHub App** replaces your `gh` token for everything pico does without you:

- Owned by `picolayer` (or you), installed on the repos pico may touch. Its private key is the
  one static secret: in the Mac's keychain for Stages 0–2, in the secrets store for Stage 3+.
- `pico cred github --repo picolayer/pico --profile ship` signs a JWT with the app key (RS256,
  at most 10 minutes, [JWT][gh-app-jwt]) and asks for an **installation token limited to that one
  repository and to the permissions the profile needs** (`contents: write`,
  `pull_requests: write` for `ship`; read-only for `investigate`). It lasts an hour and can't
  exceed what the installation has ([installation tokens][gh-app-token]). The worker gets it as
  `GH_TOKEN`; git gets it through a credential helper that calls the broker
  (`credential.helper = !pico cred git`), so nothing is written to disk.
- **Branch protection does the rest.** An installation token can't be limited to a branch, but
  a ruleset can: protect the default branch (PRs required, `pico[bot]` not in the bypass list)
  so the worst a worker can do is push a branch and open a PR.
- **Attribution changes**: PRs and commits come from `pico[bot]`, with you as co-author or
  requester in the body. That reads honestly and lets you review your own task's PR. The PR sync
  should keep using your `gh` login on the Mac, since it reads what you can see.

**In Actions:**

- Same-repo reads use `GITHUB_TOKEN` with a minimal `permissions:` block per job (naming one
  permission sets the rest to `none`, [permissions][gh-permissions]). It dies with the job, or
  after 6 hours on GitHub's runners ([GITHUB_TOKEN][gh-token]). The catch for writes: what it
  pushes starts no new workflow runs, and PRs it opens get runs that wait for approval, so CI
  wouldn't run on a worker's PR. Push and open PRs with an App token instead
  (`actions/create-github-app-token`, which also revokes the token when the job ends,
  [create-github-app-token][gh-create-app-token]).
- Cross-repo work: an App token scoped to the other repo. To keep even the App key out of
  secrets, Chainguard's Octo STS trades the job's OIDC token for a scoped GitHub token, by a
  trust policy kept in the target repo ([Octo STS][octo-sts]). GitHub has no native exchange
  for this; its own token-broker spec is an experimental draft ([spec][gh-token-broker]).

### 3.4 AWS

**In the cloud, there's no sign-in to expire:**

- **Actions:** the job asks GitHub for an OIDC token (`permissions: id-token: write`) and assumes
  a role with it (`aws-actions/configure-aws-credentials`). The role's trust policy must pin
  the token's `aud` and `sub` ([GitHub OIDC in AWS][gh-oidc-aws]): the repository, and either a
  branch or an **environment**. Environments are how tiers map: `pico-readonly` trusts any job
  of the repo; `pico-prod-read` trusts only `…:environment:pico-prod`, an environment whose
  required reviewer is you, so GitHub holds the job until you approve it on GitHub's page.
  One gotcha for this repo: repositories created, renamed or transferred after 2026-07-15 get an
  immutable `sub` with owner and repo ids (`repo:OWNER@ID/REPO@ID:…`) ([OIDC reference][gh-oidc]).
  `picolayer/pico` was renamed on 2026-12-05, so write the trust conditions from what a test
  job's token actually carries, not from the old docs' examples.
- **ECS/Fargate:** the task role (6-hour credentials from the container endpoint,
  [task roles][ecs-task-role]) is a **broker role** that can do one thing: `sts:AssumeRole` into
  the tier roles, with a session policy narrowing to the grant (a session policy can only narrow,
  [AssumeRole][sts-assumerole]), `DurationSeconds` matching the grant, and `SourceIdentity` set to
  the task id. Assuming from a role is role chaining, capped at an hour; grants are shorter
  anyway. Workers never see the task role's credentials; the broker hands them the narrowed
  session through `credential_process`.
- **EC2:** the same, from an instance profile ([IMDS credentials][ec2-imds]), IMDSv2 only with a
  hop limit of 1, so containers on the host can't reach it.

**On the Mac**, three things, cheapest first:

1. **Renew from wherever you are** (Stage 0). Today's "Sign in again" runs `aws sso login`, whose
   default since CLI 2.22 is the PKCE flow: it must finish in a browser **on the same machine**
   ([CLI SSO][cli-sso]), so it can't be done from the phone at all. `--use-device-code` brings
   back the device flow, which can. Run `aws sso login --use-device-code --no-browser`, read the
   URL and code it prints, and put them on the card, pushed as P1 when work waits on it. Tap,
   sign in on the phone with Face ID or a passkey, done: the daemon's `aws` process finishes on
   its own and the card goes.
2. **Warn before, not after.** The token cache (`~/.aws/sso/cache`) records when the session
   ends; 30 minutes out, while you're at the Mac, a quiet card says "AWS sign-in ends at 18:40,
   renew now?". Work about to make AWS calls checks first instead of failing midway. Role
   sessions already handed out keep working until their own expiry, so renewing early costs
   nothing.
3. **Stop needing your session for routine reads.** Give pico its own AWS identity for the low
   tiers with **IAM Roles Anywhere** ([Roles Anywhere][rolesanywhere]): an X.509 certificate whose
   private key stays in the Mac's keychain (the credential helper reads keys from the macOS
   Keychain or a YubiKey, and runs as a `credential_process`, [helper][rolesanywhere-helper]), a
   trust anchor in each account, and a read-only (or non-prod write) role. AWS's guidance is that
   people federate and workloads use Roles Anywhere, which is exactly this split: the daemon is a
   workload, you are a person. Prod and writes (T3 in the permissions plan) keep needing *your*
   Identity Center session, where **expiry is the feature**: it bounds how long a stolen laptop
   or a confused worker can act as you.

And one setting: an Identity Center admin can lengthen the portal session from 8 hours up to 90
days ([session duration][idc-session]); the card already links to it. (The newer "90-day
extended sessions" are for Kiro only and don't help the CLI.)

**Don't** run a credential proxy on the Mac for cloud workers to call back into (§3.9).

### 3.5 Slack

- The tokens move to the secrets store only if the lead moves (shape D); in shapes B and C,
  Slack stays on the Mac and cloud workers reach it only through `/v1/worker/slack/*` with
  their worker token (read, search, draft). No worker anywhere holds a Slack token.
- Socket Mode needs no public URL, so a cloud lead keeps working the same way.
- **Token rotation** would bound a leaked user token to 12 hours (refresh tokens are single-use),
  but it changes how pico stores and refreshes tokens, and "token rotation may not be turned off
  once it's turned on" ([rotation][slack-rotation]). Worth it once a cloud lead holds the token;
  not before. Without it, Slack's access tokens never expire ([tokens][slack-tokens]).
- Only one pico should hold the Socket Mode connection; moving the lead means handing it over,
  not running both ([Socket Mode][slack-socket]).
- Revoking is `auth.revoke` ([auth.revoke][slack-revoke]); `pico slack forget` deletes the file
  today, and should call it first.

### 3.6 pico's own tokens

- **Workers**: the permissions plan's per-task worker token, never the API token. A remote worker
  is the case that forces it: a runner must never hold a token that can answer decisions.
- **A cloud lead's API**: per-device tokens for the Mac and phones (as phones have today), on the
  tailnet only. The single `token` file stays a localhost thing.

### 3.7 Apple push key

Stays on the Mac until shape D, then goes to the secrets store, read by the lead at start. Its
blast radius is notifications to pico's phones, which makes it a phishing vector rather than a
data leak. design.md's planned push relay, needed for other people's Macs anyway, is where it
lives long term.

### 3.8 Tailscale

Cloud parts join the tailnet with **tagged** identities (`tag:pico-lead`, `tag:pico-worker`),
workers as **ephemeral** nodes, removed soon after they stop ([ephemeral nodes][ts-ephemeral]).
The policy allows: phones → lead (pico's port), workers → lead (the worker API only), lead →
workers (SSH, for §2.2 option 2). Nothing else. No auth key sits in a secret: Tailscale's
workload identity federation (generally available since February 2026) admits a node from a
GitHub Actions OIDC token or, on AWS, from STS's new outbound identity tokens
([Tailscale WIF][ts-wif], [AWS outbound federation][aws-outbound]).

### 3.9 Forwarding the Mac's credentials vs cloud identities

The tempting shortcut is a **credential proxy on the Mac**: cloud workers call back over the
tailnet, and the Mac answers with whatever it has (AWS from your SSO session, the `gh` token,
the Claude login), like SSH agent forwarding.

| | Forward from the Mac | Cloud-native identities |
|---|---|---|
| Setup | None: reuses every sign-in you have | A GitHub App, IAM roles and OIDC trust, a Claude credential for runners |
| Works when the Mac sleeps | No, which defeats most of the reason to use the cloud | Yes |
| AWS expiry | Still yours, still 8 hours, still a browser | Gone for workloads; stays for you, on purpose |
| What a compromised runner gets | An oracle for everything you can do, for as long as the tunnel is up | One repo for an hour, one narrowed AWS session for minutes, one task's worker API |
| Audit | Everything looks like you, from your Mac | CloudTrail `SourceIdentity` and `pico[bot]` say which task did it |
| Revocation | Cut the tunnel | Stop minting; what's out expires in minutes |

**Recommendation: cloud-native, with no forwarding path at all.** The one exception is not
forwarding but placement: work that truly needs *your* identity (a prod change you approved, a
Slack post as you) runs on the Mac, or as a step you take yourself. The broker interface is what
makes this cheap: `pico cred aws --tier readonly` returns Roles Anywhere credentials on the
Mac and task-role-derived ones on Fargate; the worker can't tell.

### 3.10 Signing in again, from the phone

One card kind for every sign-in that expires or breaks, instead of per-provider code:

- **What it carries**: the provider and account, a device code and verification URL when the
  provider has a device flow, when it expires, and what work waits on it.
- **Where it goes**: P2 normally; **P1 and pushed** when work is blocked on it; a quiet
  heads-up before expiry when the provider says when that is.
- **Providers**: AWS (`aws sso login --use-device-code`; not the default PKCE flow, which only
  finishes on the same machine), GitHub (`gh auth login`'s device flow), Codex
  (`codex login --device-auth`, beta). Claude's `/login` isn't offered this way; `setup-token`
  tokens last a year, so that card is a reminder two weeks ahead, done at the Mac.
  Federated identities (§3.1, §3.4, §3.8) need no card at all, which is the point of them.
- **In the cloud** the same card is the only way: a headless lead has no browser. It asks you,
  you finish on the phone, the lead's process completes the flow.

### 3.11 Where static secrets live

What's left after the above is short: the GitHub App key, the Slack tokens and the push key
(only once the lead moves), an Anthropic or OpenAI key if you choose one, and tokens for MCP
servers that have no better option.

- **On the Mac**: the macOS keychain, not files in pico's folder. `slack.json` and `push/`
  should move into it anyway; it ends the "workers can read it" row for both.
- **In AWS**: **Secrets Manager**. It's in the account already, access is IAM (so OIDC and task
  roles reach it with nothing new), every read is in CloudTrail, and five secrets cost about $2 a
  month ($0.40 per secret, [pricing][sm-pricing]). Actions reads it through
  `aws-actions/aws-secretsmanager-get-secrets` after the OIDC step, as masked variables
  ([guide][sm-github]). Parameter Store's standard tier is free and fine too, with fewer
  features.
- **In Actions**: environment secrets for the few things a job must hold (the App key, if not
  using Octo STS), so only approved jobs see them.
- **1Password** fits if you already keep everything there: service accounts are limited to chosen
  vaults ([service accounts][op-sa]), and its new Credential Broker (preview) admits GitHub and
  AWS workloads by OIDC ([broker][op-broker]). **Vault** fits a team with a platform group: leases
  revoke at once, and a community plugin mints GitHub App tokens
  ([Vault AWS][vault-aws], [plugin][vault-github]). For one person, neither earns its keep over
  Secrets Manager plus the keychain; pico's broker already does the "dynamic secrets" part.

---

## 4. Security

### 4.1 Least privilege per worker, in the cloud

The permissions plan's layers carry over, and two get stronger:

| Layer (permissions plan) | On the Mac | In the cloud |
|---|---|---|
| Credentials | Minted per grant by `pico cred` | The same broker; tier roles, App tokens, proxy-held model keys |
| The gate (`PreToolUse` → daemon) | Every tool call decided in Rust | The same, over the worker API. Batch jobs (§2.2 option 1) have no line to the lead, so they run the same policy code on the runner against their fixed scope. Either way it fails closed |
| OS sandbox | Seatbelt, per task | **A VM or container per task**: there's nothing of yours on the host to read |
| Workspace | A worktree per task | **A checkout per runner**: same branch naming, pushed per turn |
| Network | Sandbox domain list | **Egress allowlist** (security group plus a proxy, or Actions with a firewall step): GitHub, package registries, the model endpoint, the tailnet |

Profiles become **pre-granted scopes** for batch workers (§2.2 option 1): a GitHub Actions job runs
with exactly its profile's baseline and envelope, because nobody is there to grant more mid-turn.
That's a feature: the job's credentials *are* its scope.

### 4.2 Blast radius if a cloud runner is compromised

Assume an attacker controls a worker process (a malicious dependency, a poisoned issue the
worker read, a bug):

| They'd get | With forwarded credentials | With this design |
|---|---|---|
| GitHub | Your token: every repo and org you can touch, until you notice | One repo, the profile's permissions, for at most an hour; can't merge to the protected branch |
| AWS | Your permission set in every account the proxy serves | One tier role, narrowed by session policy, for 15–60 minutes; `SourceIdentity` names the task |
| Claude / OpenAI | Your subscription or key | A per-task proxy token with a budget, or a federated token or Bedrock session that expires within the hour |
| Slack | Post as you | Nothing: drafting goes through the lead and you tap Send |
| pico | Answer decisions, start more work | One task's worker API: report, ask, draft |
| Other tasks | Whatever shares the host | Nothing: one VM or container per task, ephemeral |

### 4.3 Prompt injection with secrets in reach

Cloud workers read more untrusted text than local ones: issues and comments from anyone,
PR diffs, web pages. The three things that make that dangerous are private data, untrusted
input, and a way to send data out. The design removes or limits each:

- **Who can start work.** A GitHub-triggered job (shape C) checks that whoever triggered it has
  write access before running with any write token, as Anthropic's and OpenAI's actions both do
  ([claude-code-action security][cc-action-security], [codex-action][codex-action]); anyone else
  gets `investigate` with read-only tokens, or nothing. Never `pull_request_target` with a
  checkout of the PR's code, the classic "pwn request"; GitHub now blocks `pull_request_target`
  by default in public repos, from 2026-12-02 ([pull_request_target][gh-prt]).
- **The worker's own rules come from the base branch.** A PR can edit `CLAUDE.md`,
  `.claude/settings.json`, `.mcp.json` or hooks to steer the agent reviewing it. Restore those
  from the default branch before the agent starts, as claude-code-action does.
- **The workflow's own supply chain.** Pin actions (a workflow lockfile, `gh actions-lock`, or
  full SHAs, [secure use][gh-secure-use]), and check the `pico` binary a job downloads (a
  checksum or a build attestation) before running it.
- **What's in reach.** No raw long-lived secret in the worker's environment: the model key sits in
  the proxy, GitHub and AWS tokens are minted for the task and die soon after.
- **Where it can send.** The egress allowlist; Slack only as drafts.
- **Untrusted origins are clamped** (the permissions plan, §4.3): a task whose trigger traces back
  to someone other than you gets at most `fix`, and no envelope.
- **Logs and transcripts.** Mask minted tokens in Actions logs (`::add-mask::`); transcripts and
  session files uploaded as artifacts stay private to the repo and expire (retention set short).

### 4.4 Audit

One id joins everything: the task id. The broker writes every mint to pico's event log (task,
grant, what, how long, why). AWS sessions carry it as `SourceIdentity` and the session name,
so CloudTrail shows which task did what. GitHub shows `pico[bot]`, with the task id in the
branch name and the PR body. Actions runs are named after the task.

### 4.5 Revocation

- **The kill switch** (stop a task, or stop everything) makes the broker refuse new mints at
  once; what's out expires on its own (minutes for AWS, at most an hour for GitHub).
- **Faster when it matters**: GitHub installation tokens can be revoked by API; AWS can deny
  every session of a role issued before now (`aws:TokenIssueTime`, the console's "Revoke active
  sessions"); Tailscale removes the node; Slack `auth.revoke`.
- **Standing secrets** (the App key, an API key) rotate on a schedule and at once on suspicion;
  each lives in exactly one place, so rotation is one change.

---

## 5. Recommended path

### Stage 0: the Mac first (2–4 days)

- **Renew from the phone**: device-code AWS sign-in on the card (today's PKCE default can't be
  finished off the Mac), pushed when work waits on it; a heads-up before expiry. Changes in
  `crates/daemon/src/signin.rs` (parse the CLI's output, card fields for the code) and the
  phone's card view. ~1–2 days.
- **Workers stop inheriting API keys**: drop `ANTHROPIC_*` and `OPENAI_*` from the worker's
  environment unless a worker is meant to bill the API (§1). An hour.
- **The permissions plan's Phase 1** (worker token, deny-reads on pico's folder). It's the
  prerequisite for every remote shape: a remote worker must never hold your API token.
  Already planned.
- **You**: lengthen the Identity Center session if the 8-hour default is what bites.

### Stage 1: the broker, on the Mac (1–2 weeks)

The permissions plan's Phase 4, pulled forward, because everything later reuses it:

- `pico cred github` (App installation tokens per task and profile) and a git credential helper.
- `pico cred aws` (`credential_process`): down-scoped `AssumeRole` per grant, from your session for
  now, from Roles Anywhere for the read-only tier once its trust anchor exists.
- Workers start with a scrubbed environment (no `AWS_*`, no `GH_TOKEN`, no API keys) plus what
  the broker hands them.
- `slack.json` and `push/` move into the keychain.
- **You**: create the GitHub App and install it; create `pico-readonly` (and maybe
  `pico-nonprod-write`) roles in the accounts pico should reach.

### Stage 2: workers on GitHub Actions (about a week)

- A reusable workflow, `pico-worker.yml`, in `picolayer/pico`, callable from other repos:
  inputs are the task id, the brief, the profile, and a session to resume. It checks out the
  task's branch at a fixed path, gets credentials (`GITHUB_TOKEN` or an App token; OIDC to the
  tier role; Claude through the chosen option), runs one turn, pushes, and uploads the report,
  session and task folder.
- The lead: a placement rule (repo-only work with a GitHub remote, no Mac-only needs), dispatch
  with `gh workflow run`, poll the run, read the artifacts. Cards show "running on GitHub" with
  the run's link.
- Optional: `@pico` in an issue or PR comment from a collaborator starts the same workflow
  (shape C), and its result comes back through the PR sync.
- **You**: pick the Claude credential for runners (§6): a federation rule in the Claude
  Console, or a `setup-token` token in an environment secret to start; and add the OIDC trust to
  the AWS roles.

### Stage 3: workers on AWS (2–3 weeks)

- One worker host (EC2 with an instance profile) or Fargate tasks, joined to the tailnet as
  `tag:pico-worker`. Start with stdio over Tailscale SSH (§2.2 option 2) to learn what breaks;
  build `pico worker` (option 3) once it's worth surviving the Mac sleeping.
- Broker backend: the task role assumes tier roles; Secrets Manager for what's static.
- For: long tasks, prod-read investigations, anything needing a network Actions can't reach.

### Stage 4: the lead in the cloud (4–6 weeks, only if it pays)

The store on EBS with S3 backups; the API on the tailnet with per-device tokens; the Mac as a
`pico node` for Mac-only work; Slack, push key and App key in Secrets Manager. Do it if Stages 2–3
show work stalling because the Mac slept or was offline: count those stalls first (tasks that
waited on the Mac, remote workers that lost their lead).

---

## 6. Decisions for you

- **Claude for cloud workers**: workload identity federation (API billing, no stored secret, a
  spend limit per workspace), Bedrock (API billing through AWS, no Anthropic secret, needs
  `model.rs` work for the lead), or your subscription through `setup-token` (no extra cost, a
  one-year secret, yours alone, and sharing your plan's limits with everything local).
  Recommendation: federation for Stage 2, with `setup-token` only to try it on your own repos
  before the federation rule exists; Bedrock for Stage 3 on AWS.
- **The GitHub App**: owned by `picolayer`, named `pico`, installed on which repos.
- **PRs from `pico[bot]`** instead of from you. Recommendation: yes.
- **AWS**: which accounts get pico roles, and whether the Mac gets a Roles Anywhere identity for
  read-only work.
- **Whether the lead should ever leave the Mac**: decided by Stage 2–3 numbers, not now.

---

## 7. Open questions

- Do claude.ai connectors load in a headless run authenticated with a `setup-token` token? If
  not, Stage 2 needs explicit MCP servers for Better Stack and GitHub from the start.
- Session files moved between machines: does `--resume` accept a session restored to the same
  path on another host? Expected yes (they're plain JSONL), to test.
- Codex in the cloud: worth it before pico drives Codex through `app-server` (which can ask)?
- How the gate behaves with 50–150 ms to a remote lead instead of 10–30 ms locally; batching or a
  local policy cache on the runner.
- Claude Code's headless docs say `--bare` "will become the default for `-p`" ([headless][cc-headless]).
  Bare runs skip user settings and ignore `CLAUDE_CODE_OAUTH_TOKEN`. That changes how every
  worker, local or remote, gets its settings and credentials; pico should pass `--bare` (or not)
  explicitly before it flips, and generate worker settings as the permissions plan proposes.
- Does Anthropic's federation accept AWS's new outbound identity tokens as an issuer? If so,
  Stage 3 can use federation instead of Bedrock and keep one billing path.

---

## 8. Sources

Checked 2026-12-05. Code references are to `main` at `aca83a9`.

**Anthropic and OpenAI**

- [Claude Code: authentication](https://code.claude.com/docs/en/authentication): precedence, `setup-token`, where credentials live, federation variables
- [Claude Code: apiKeyHelper](https://code.claude.com/docs/en/settings-reference#apikeyhelper)
- [Claude Code on Amazon Bedrock](https://code.claude.com/docs/en/amazon-bedrock)
- [Anthropic: workload identity federation](https://platform.claude.com/docs/en/manage-claude/workload-identity-federation)
- [Claude Code GitHub Actions](https://code.claude.com/docs/en/github-actions)
- [claude-code-action: security](https://github.com/anthropics/claude-code-action/blob/main/docs/security.md)
- [Claude Code: legal and compliance](https://code.claude.com/docs/en/legal-and-compliance)
- [Agent SDK overview](https://code.claude.com/docs/en/agent-sdk/overview)
- [Anthropic Consumer Terms](https://www.anthropic.com/legal/consumer-terms)
- [Claude Code: headless mode](https://code.claude.com/docs/en/headless)
- [Claude Code: devcontainer](https://code.claude.com/docs/en/devcontainer)
- [Codex: authentication](https://learn.chatgpt.com/docs/auth)
- [Codex: CI/CD auth](https://learn.chatgpt.com/docs/auth/ci-cd-auth)
- [Codex: non-interactive mode](https://learn.chatgpt.com/docs/non-interactive-mode)
- [openai/codex-action](https://github.com/openai/codex-action)
- [OpenAI: workload identity federation](https://developers.openai.com/api/docs/guides/workload-identity-federation)

**GitHub**

- [GitHub: OIDC reference](https://docs.github.com/en/actions/reference/security/oidc): claims, `sub` formats, the immutable `sub` for repos created or renamed after 2026-07-15
- [GitHub: OIDC in AWS](https://docs.github.com/en/actions/how-tos/secure-your-work/security-harden-deployments/oidc-in-aws)
- [GitHub: GITHUB_TOKEN](https://docs.github.com/en/actions/concepts/security/github_token)
- [GitHub: workflow permissions](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#permissions)
- [GitHub App installation tokens](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-an-installation-access-token-for-a-github-app)
- [GitHub App JWTs](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-a-json-web-token-jwt-for-a-github-app)
- [actions/create-github-app-token](https://github.com/actions/create-github-app-token)
- [Octo STS](https://github.com/octo-sts/app)
- [gh-aw token broker spec (draft)](https://github.github.com/gh-aw/specs/token-broker-specification/)
- [GitHub Actions runner pricing](https://docs.github.com/en/billing/reference/actions-runner-pricing)
- [GitHub Actions limits](https://docs.github.com/en/actions/reference/limits): 6 hours per job on GitHub's runners
- [GitHub: pull_request_target](https://docs.github.com/en/actions/reference/security/securely-using-pull_request_target)
- [GitHub Actions: secure use](https://docs.github.com/en/actions/reference/security/secure-use)

**AWS**

- [IAM Identity Center: session duration](https://docs.aws.amazon.com/singlesignon/latest/userguide/user-interactive-sessions.html)
- [AWS CLI: SSO concepts](https://docs.aws.amazon.com/cli/latest/userguide/cli-configure-sso-concepts.html)
- [AWS CLI: configuring SSO](https://docs.aws.amazon.com/cli/latest/userguide/cli-configure-sso.html): PKCE by default since 2.22.0; `--use-device-code`
- [AWS SDKs: login credentials](https://docs.aws.amazon.com/sdkref/latest/guide/feature-login-credentials.html)
- [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html): durations, role chaining, session policies, `SourceIdentity`
- [IAM outbound identity federation](https://docs.aws.amazon.com/IAM/latest/UserGuide/id_roles_providers_outbound.html)
- [IAM Roles Anywhere](https://docs.aws.amazon.com/rolesanywhere/latest/userguide/introduction.html)
- [Roles Anywhere credential helper](https://docs.aws.amazon.com/rolesanywhere/latest/userguide/credential-helper.html)
- [ECS task IAM roles](https://docs.aws.amazon.com/AmazonECS/latest/developerguide/task-iam-roles.html)
- [EC2 instance metadata credentials](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/instance-metadata-security-credentials.html)
- [Lambda limits](https://docs.aws.amazon.com/lambda/latest/dg/gettingstarted-limits.html)
- [SSM Session Manager](https://docs.aws.amazon.com/systems-manager/latest/userguide/session-manager.html)
- [ECS Exec](https://docs.aws.amazon.com/AmazonECS/latest/developerguide/ecs-exec.html)
- [Fargate pricing](https://aws.amazon.com/fargate/pricing/)
- [EC2 on-demand pricing](https://aws.amazon.com/ec2/pricing/on-demand/)
- [Secrets Manager pricing](https://aws.amazon.com/secrets-manager/pricing/)
- [Secrets Manager in GitHub Actions](https://docs.aws.amazon.com/secretsmanager/latest/userguide/retrieving-secrets_github.html)

**Slack, Tailscale, secrets stores**

- [Slack: tokens](https://docs.slack.dev/authentication/tokens)
- [Slack: token rotation](https://docs.slack.dev/authentication/using-token-rotation)
- [Slack: Socket Mode](https://docs.slack.dev/apis/events-api/using-socket-mode)
- [Slack: auth.revoke](https://docs.slack.dev/reference/methods/auth.revoke)
- [Tailscale: userspace networking](https://tailscale.com/kb/1112/userspace-networking)
- [Tailscale: ephemeral nodes](https://tailscale.com/kb/1111/ephemeral-nodes)
- [Tailscale: workload identity federation](https://tailscale.com/docs/features/workload-identity-federation)
- [1Password service accounts](https://www.1password.dev/service-accounts/get-started/)
- [1Password Credential Broker](https://www.1password.dev/brokered-access.md)
- [Vault AWS secrets engine](https://developer.hashicorp.com/vault/docs/secrets/aws)
- [vault-plugin-secrets-github](https://github.com/martinbaillie/vault-plugin-secrets-github)

[cc-auth]: https://code.claude.com/docs/en/authentication
[cc-settings]: https://code.claude.com/docs/en/settings-reference#apikeyhelper
[cc-bedrock]: https://code.claude.com/docs/en/amazon-bedrock
[anth-wif]: https://platform.claude.com/docs/en/manage-claude/workload-identity-federation
[cc-actions]: https://code.claude.com/docs/en/github-actions
[cc-action-security]: https://github.com/anthropics/claude-code-action/blob/main/docs/security.md
[cc-legal]: https://code.claude.com/docs/en/legal-and-compliance
[cc-sdk]: https://code.claude.com/docs/en/agent-sdk/overview
[consumer-terms]: https://www.anthropic.com/legal/consumer-terms
[cc-headless]: https://code.claude.com/docs/en/headless
[cc-devcontainer]: https://code.claude.com/docs/en/devcontainer
[codex-auth]: https://learn.chatgpt.com/docs/auth
[codex-ci]: https://learn.chatgpt.com/docs/auth/ci-cd-auth
[codex-noninteractive]: https://learn.chatgpt.com/docs/non-interactive-mode
[codex-action]: https://github.com/openai/codex-action
[openai-wif]: https://developers.openai.com/api/docs/guides/workload-identity-federation
[gh-oidc]: https://docs.github.com/en/actions/reference/security/oidc
[gh-oidc-aws]: https://docs.github.com/en/actions/how-tos/secure-your-work/security-harden-deployments/oidc-in-aws
[gh-token]: https://docs.github.com/en/actions/concepts/security/github_token
[gh-permissions]: https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#permissions
[gh-app-token]: https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-an-installation-access-token-for-a-github-app
[gh-app-jwt]: https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-a-json-web-token-jwt-for-a-github-app
[gh-create-app-token]: https://github.com/actions/create-github-app-token
[octo-sts]: https://github.com/octo-sts/app
[gh-token-broker]: https://github.github.com/gh-aw/specs/token-broker-specification/
[gh-pricing]: https://docs.github.com/en/billing/reference/actions-runner-pricing
[gh-limits]: https://docs.github.com/en/actions/reference/limits
[gh-prt]: https://docs.github.com/en/actions/reference/security/securely-using-pull_request_target
[gh-secure-use]: https://docs.github.com/en/actions/reference/security/secure-use
[idc-session]: https://docs.aws.amazon.com/singlesignon/latest/userguide/user-interactive-sessions.html
[sso-concepts]: https://docs.aws.amazon.com/cli/latest/userguide/cli-configure-sso-concepts.html
[cli-sso]: https://docs.aws.amazon.com/cli/latest/userguide/cli-configure-sso.html
[aws-login]: https://docs.aws.amazon.com/sdkref/latest/guide/feature-login-credentials.html
[sts-assumerole]: https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html
[aws-outbound]: https://docs.aws.amazon.com/IAM/latest/UserGuide/id_roles_providers_outbound.html
[rolesanywhere]: https://docs.aws.amazon.com/rolesanywhere/latest/userguide/introduction.html
[rolesanywhere-helper]: https://docs.aws.amazon.com/rolesanywhere/latest/userguide/credential-helper.html
[ecs-task-role]: https://docs.aws.amazon.com/AmazonECS/latest/developerguide/task-iam-roles.html
[ec2-imds]: https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/instance-metadata-security-credentials.html
[lambda-limits]: https://docs.aws.amazon.com/lambda/latest/dg/gettingstarted-limits.html
[ssm-session]: https://docs.aws.amazon.com/systems-manager/latest/userguide/session-manager.html
[ecs-exec]: https://docs.aws.amazon.com/AmazonECS/latest/developerguide/ecs-exec.html
[fargate-pricing]: https://aws.amazon.com/fargate/pricing/
[ec2-pricing]: https://aws.amazon.com/ec2/pricing/on-demand/
[sm-pricing]: https://aws.amazon.com/secrets-manager/pricing/
[sm-github]: https://docs.aws.amazon.com/secretsmanager/latest/userguide/retrieving-secrets_github.html
[slack-tokens]: https://docs.slack.dev/authentication/tokens
[slack-rotation]: https://docs.slack.dev/authentication/using-token-rotation
[slack-socket]: https://docs.slack.dev/apis/events-api/using-socket-mode
[slack-revoke]: https://docs.slack.dev/reference/methods/auth.revoke
[ts-userspace]: https://tailscale.com/kb/1112/userspace-networking
[ts-ephemeral]: https://tailscale.com/kb/1111/ephemeral-nodes
[ts-wif]: https://tailscale.com/docs/features/workload-identity-federation
[op-sa]: https://www.1password.dev/service-accounts/get-started/
[op-broker]: https://www.1password.dev/brokered-access.md
[vault-aws]: https://developer.hashicorp.com/vault/docs/secrets/aws
[vault-github]: https://github.com/martinbaillie/vault-plugin-secrets-github
