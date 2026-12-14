# Worker permissions: scoped by task, raised on request

**Status:** proposal, 2026-12-05. Nothing here is built yet.

Each worker should be able to do what its task needs and nothing more. That limit should be
enforced by code, credentials and the OS, not by asking the model. When a worker hits the limit,
it should stop and ask, not find a way around it. The lead grants routine requests itself and
brings the consequential ones to you, as a decision card.

Two failure modes this is meant to stop:

- **Overreach.** The worker does more than it was asked or allowed: pushes to `main`, posts as
  you, reads production customer data, edits files no other part of the task touches.
- **Literalism when stuck.** A step is denied or fails, and the worker routes around it: does the
  same thing with another tool (`Edit` denied, so `sed -i`), uses another credential (`gh auth
  token` piped into `curl`), or weakens the check (`--no-verify`, a skipped test, CI edited)
  until the task "passes".

---

## 1. Where monism is today

The lead side is already careful. The worker side mostly trusts Claude Code's own settings.

| Area | Today | Where |
|---|---|---|
| How workers start | `claude -p --permission-prompt-tool stdio`, `--allowedTools` = `[worker].allowed_tools` + `monism slack *`, `--disallowedTools AskUserQuestion`, `--add-dir` for the task folder and attachments | `crates/core/src/lead/workers.rs:205`, `crates/agents/src/claude.rs:127` |
| Whose settings | `[worker].setting_sources` is unset by default, so workers run with **your** Claude Code settings: your permission mode (auto mode), your allow rules, your hooks and **every MCP server you have**. design.md says so: "Workers keep their abilities." | `crates/core/src/config.rs:303`, `docs/design.md` (Other people's words) |
| What reaches monism | Only the calls Claude Code itself would prompt for, as `can_use_tool`. `on_permission` denies `AskUserQuestion` with guidance, then allows through `Autonomy::allows` (read-only tools, plus prefix commands with no `; \| > && $(`), then reuses an earlier answer by `Scope`, and otherwise raises an "Allow Bash: …?" card at P1 | `crates/core/src/lead/handlers.rs:340`, `crates/core/src/config.rs:352` |
| Codex | `codex exec --sandbox workspace-write`. It has no approvals at all, so it never asks | `crates/agents/src/codex.rs` (header) |
| Lead-side guards | Tool sets gated by trust: steps triggered by a worker or by Slack don't get `tools::ACTING`. Also `flag_risk`, `risk::signs` on tapped steps, `<untrusted>` tags and quarantine | `crates/core/src/model.rs:211`, `crates/core/src/lead/actions.rs:126`, `crates/core/src/risk.rs` |
| Scopes and the decision log | `Scope::{Once, Task, Situation, Standing}`, `AnsweredBy::{Me, Rule, DecisionLog}`. The panel answers once; the CLI can set scopes | `crates/protocol/src/lib.rs:1141` |
| Stuck signals | A silence timeout, a nudge after no report, and `TurnOutcome.denied_tools`, which is logged but not used | `handlers.rs:324`, `crates/agents/src/lib.rs:176` |
| Where work runs | In `task.repo`, which is your own checkout. Several tasks can run in the same repo at once, with no worktree | `workers.rs:206` |

### The gap to close first

The worker's `monism` CLI authenticates with **your full API token**, read from
`$MONISM_HOME/token` (`crates/daemon/src/main.rs:317`). Workers run as your OS user, so they
can read that file. They can also read `slack.json` (your Slack user token) and `monism.db`.
That means a worker can, today:

- answer its own permission card (`POST /v1/decisions/{id}/answer`);
- post to `/v1/messages` as you (`Source::Me`, trusted), which starts a lead step that has the
  acting tools, so it can start more workers;
- change autonomy settings or plant a learned rule (`PUT /v1/settings`, `PUT /v1/learned`);
- post to Slack as you directly, which skips the draft card.

"Workers only draft" and "only you answer decisions" hold today by convention, not because the
worker lacks the ability. Every later layer depends on fixing this, so it is in Phase 1.

---

## 2. Goals and non-goals

**Goals**

- Least privilege by default: a task gets a scope at start, and everything outside it is denied
  or asked about.
- Enforcement outside the model: credentials, a gate on every tool call, and the OS sandbox. The
  prompt only explains the rules.
- Asking costs less than working around: a denial says how to ask, and a workaround attempt
  stops the turn.
- Code decides routine requests, the lead decides the gray zone, and you decide what is
  consequential. Untrusted text can never raise what is allowed.
- Everything is in the event log: scopes, grants, denials and conduct.
- No added latency for calls inside the scope, and one card per ask.

**Non-goals**

- Classifying every shell command perfectly. Anything unknown is boxed by the sandbox or asked
  about.
- Defending against a malicious local user. You are the root of trust.
- Multi-user policy. Team policy follows the plan for team rules in design.md.

---

## 3. Overview

```mermaid
sequenceDiagram
    participant U as You
    participant L as Lead (core)
    participant P as Policy (code)
    participant G as Gate (hook → daemon)
    participant W as Worker
    U->>L: "fix the flaky retry test and open a PR"
    L->>P: start_worker{profile: ship, because: "open a PR"}
    P-->>W: scope + per-task token + settings (hook, sandbox, MCP list)
    W->>G: tool call (Edit src/retry.rs)
    G->>P: classify → write.repo, T1, in scope
    G-->>W: allow
    W->>G: tool call (git push origin fix/retry)
    G->>P: git.push, T2, in envelope
    G-->>W: allow (grant g3 recorded)
    W->>G: tool call (gh pr merge 412)
    G->>P: gh.merge, T3, not in scope
    G-->>W: ask → can_use_tool held
    P->>L: elevation e7 (tier T3 → human)
    L->>U: card "Let Fix flaky retry test merge PR #412?"
    U-->>L: Allow once
    L-->>W: permission allowed (grant g4, 1 use, 15 min)
```

There are five layers, strongest first. Each layer only has to stop what the layers above it
let through:

1. **Credentials**: what the worker holds at all.
2. **The gate**: a decision on every tool call, made in Rust from the task's scope and its grants.
3. **The OS sandbox**: Bash can only write and connect where the scope says.
4. **Workspace isolation**: a worktree per writing task.
5. **The prompt**: the scope written out, so the model plans within it. It explains the rules
   but does not enforce them.

---

## 4. Capability model

### 4.1 Capabilities describe effects, not tools

A capability names what a call does, not which tool does it. A write to `src/retry.rs` is
`write.repo` whether it comes from `Edit`, `sed -i` or `python -c`. A denial therefore covers
every way of doing the same thing, and "do it with another tool" has nowhere to go.

| Capability | Resource qualifier | Examples | Base tier |
|---|---|---|---|
| `read.repo` | paths | Read, Grep, Glob, `cat`, `rg` in the worktree, task folder and attachments | T0 |
| `read.local` | paths | other code folders on this Mac | T1 |
| `write.work` | the task folder | write-ups, data | T0 |
| `write.repo` | path globs | Edit, Write, `sed -i`, `mv`, `rm` inside the worktree | T1 |
| `exec.build` | repo | tests, builds, linters, package scripts | T1 |
| `exec.install` | registry | `cargo add`, `bun add`, `pip install` (network, supply chain) | T2 |
| `exec.opaque` | — | `eval`, `bash -c "$X"`, `python -c`, a heredoc into an interpreter | T1 in the sandbox, else ask |
| `net.fetch` | domain | WebFetch, `curl` GET | T0 for docs, T1 otherwise |
| `net.send` | domain | POST or upload to a host outside the scope | T3 |
| `git.local` | repo | commit, branch, stash | T1 |
| `git.push` | remote:branch | to a branch the task created: T2. To the default or a protected branch: T3. Force push: T3, or T4 on the default branch | T2 |
| `gh.read` | repo | `gh pr view`, `gh api` GET, GitHub MCP reads | T0 |
| `gh.write.own` | repo | a draft PR, comments on the task's own PR, opening an issue | T2 |
| `gh.write` | repo | approving or merging, closing others' issues, labels, releases | T3 |
| `gh.admin` | repo | settings, collaborators, deleting a repo | T4 |
| `slack.read`, `slack.draft` | — | `monism slack read/search/who/draft` | T0 |
| `slack.send` | — | posting as you | never for a worker: you tap Send |
| `cloud.read` | provider/account/env | describe and list calls, metrics, logs | T1 non-prod. Prod metadata T2. Prod data (logs with customer data, DB rows) T3 |
| `cloud.write` | provider/account/env | changing resources | T2 non-prod, T3 prod. Deleting or terminating in prod: T4 |
| `db.read` / `db.write` | database/env | `psql`, Tiger MCP, Turso | read prod T3, write prod T4 |
| `money.spend` | amount cap | paid APIs, provisioning, purchases | T3, always asked, with a cap |
| `access.change` | — | IAM, invites, sharing files, adding collaborators | T3, or T4 for admin rights |
| `mac.control` | apps/sites, minutes | screen and browser (design.md: Agents using your computer) | T3, time-boxed |
| `secrets.read` | — | the keychain, `~/.aws/credentials`, `~/.ssh`, `gh auth token`, values in `.env`, monism's own folder | never: credentials are minted for the worker instead (§5.1) |
| `monism.self` (tamper) | — | monism's token, DB, settings or learned rules; `.claude/settings*`, hooks, git hooks; `--no-verify`; disabling the gate or the sandbox; `sudo` | never |

MCP tools are classified from the tool's MCP annotations (`readOnlyHint`, `destructiveHint`,
`openWorldHint`) by default, with a table that overrides them per server. For example, GitHub
`merge_pull_request` is `gh.write` (T3), `delete_repository` is `gh.admin` (T4), Better Stack
`resolve_incident` is `cloud.write` prod (T3), and Google Drive `share_file` is
`access.change`. A tool with no annotation and no table entry is treated as writing: T3.

### 4.2 Tiers

Code works out the tier from the call. It starts at the capability's base and moves up by fixed
modifiers. Text, whether the worker's or anyone's, can never lower it.

| Tier | Meaning | Who grants it |
|---|---|---|
| **T0 Observe** | Reads within the scope; nothing leaves the Mac | Baseline for every task |
| **T1 Local, reversible** | Changes on this Mac that git undoes | Baseline for code tasks |
| **T2 Shared, reversible** | Others can see it and it is easy to undo: push a branch, draft PR, staging write | The lead: code if the capability is in the task's envelope, a lead step if not |
| **T3 Consequential** | Outward-facing, production, other people's data, money, sending, or hard to undo | You, per grant (or a standing policy you set) |
| **T4 Never by elevation** | Tampering, raw secrets, destructive in prod, admin access | Not grantable. You do it yourself, or start a task for exactly that from your own message (break-glass, §6.5) |

Modifiers, each raising the tier by one step:

- **Environment**: prod, or an unknown environment treated as prod.
- **One-way**: the change has no undo, or the undo loses data.
- **Audience**: people outside you see it.
- **Data**: customer data, secrets or PII.
- **Money**: it costs something.

### 4.3 Profiles: defaults by task type

The lead picks a profile at `start_worker`. Each profile has a **baseline** (allowed outright)
and an **envelope** (T2 capabilities the lead may grant without a model call when the worker
asks).

| Profile | For | Baseline | Envelope |
|---|---|---|---|
| `investigate` | why is X, research, reviews, audits | T0 + `net.fetch` + `gh.read` + `cloud.read` non-prod + `slack.read/draft` | prod metadata reads |
| `fix` | a code change, locally | `investigate` + `write.repo` (the worktree) + `exec.build` + `git.local` | `git.push` to a new branch, `exec.install` |
| `ship` | a fix that ends in a PR | `fix` + `git.push` to the task's branch + `gh.write.own` | mark the PR ready, rerun CI |
| `ops` | incidents | `investigate` + prod metadata (metrics, logs without data) | non-prod `cloud.write` |
| `reply` | drafting messages | `slack.read/draft` + `read.repo` | — |
| `custom` | anything else | an explicit list | an explicit list |

`start_worker` gains:

```rust
pub struct StartWorker {
    // ...as today...
    /// What the work may do. Omitted: `investigate`.
    pub scope: Option<ScopeRequest>,
}

pub struct ScopeRequest {
    pub profile: Profile,              // investigate | fix | ship | ops | reply | custom
    pub add: Vec<CapabilityRequest>,   // beyond the profile
    pub envelope: Vec<CapabilityRequest>,
    pub paths: Vec<String>,            // write globs inside the worktree, when it's clear
    /// The user's own words that ask for anything T2+ in `add` ("open a PR", "merge it when CI
    /// is green"), quoted exactly.
    pub because: Option<String>,
}
```

**Intent binding by quote.** Anything at T2 or above in the baseline needs `because`. Code
checks it is an exact substring of the text of a trusted signal (`Source::Me`) behind this
task. The check is cheap, deterministic and robust to prompt injection, because the lead
cannot quote you saying something you never said. A T3 capability can be in the baseline only
this way ("merge it when green"). Anything else at T3 is asked about each time.

**Clamps for untrusted origins.** A task whose trigger is not trusted is capped. That covers a
step tapped on a card that came from Slack, a check a promise scheduled, and anything else whose
`signal_id` leads back to an untrusted source. Its profile is at most `fix`, its envelope is
empty, and T3 requests always go to you. This extends today's `risk::signs` screening for
tapped steps.

You see the scope on the task as chips: `can edit` · `can push a branch` · `read-only`.

---

## 5. Enforcement

### 5.1 Credentials: hold only what the scope needs

This is the strongest layer. A worker cannot misuse what it does not hold.

- **A worker token, not your token.** Each worker gets `MONISM_WORKER_TOKEN`, a random token
  stored hashed and bound to one task. It reaches only `/v1/worker/*`: Slack
  read/search/who/style/draft, gate, elevate, and the task's own trace. It cannot answer
  decisions, post messages, change settings or learned rules, or stop work, and it ends when the
  task does. The `monism` CLI prefers it when it is set. The auth layer
  (`require_token`, `crates/daemon/src/lib.rs:250`) gets a role check.
- **monism's own files are off limits.** A deny-read on `$MONISM_HOME` covers the token,
  `slack.json`, `monism.db` and `devices.json`; only the task's own `work/<id>` stays readable.
  It is enforced twice: by Claude Code permission rules (`Read(//…/monism/**)`, `Edit(…)`),
  which hold even when the daemon is down, and by the sandbox for Bash.
- **Cloud credentials are minted per grant.** The worker's environment is scrubbed of
  `AWS_PROFILE` and `AWS_*`, and `~/.aws` is unreadable. Instead, `credential_process = monism
  cred aws` hands out STS credentials from `AssumeRole`, using a role per tier
  (`monism-readonly`, `monism-nonprod-write`). A session policy narrows them to the granted
  actions and resources, and `DurationSeconds` matches the grant's expiry (15 minutes or more).
  When the grant is revoked, the next refresh fails.
- **GitHub credentials are minted per task.** `GH_TOKEN` is a GitHub App installation token
  (1 hour, one repository, only the permissions the scope needs: `contents:write`,
  `pull_requests:write`). Until that app exists, `gh` uses your login and the gate is the only
  control. This gap is written down (§10).
- **MCP servers by scope.** Workers run with `--strict-mcp-config --mcp-config <per-task.json>`:
  only the servers the profile needs, and tools that are T3 or T4 left out unless granted.
  Today this session (a design-doc task) can reach GitHub `delete_repository`, Better Stack
  `resolve_incident`, Drive `share_file` and AWS `run_script`. It needs none of them.

### 5.2 The gate: every tool call, decided in Rust

Every tool call goes through a `PreToolUse` hook on all tools (`matcher: "*"`), which monism
passes to each worker with `--settings <json>`:

```json
{"hooks": {"PreToolUse": [{"matcher": "*", "hooks": [{"type": "command", "command": "monism gate"}]}]}}
```

`monism gate` reads the hook's JSON (`tool_name`, `tool_input`, `cwd`, `session_id`) and calls
`POST /v1/worker/gate` with the worker token. The daemon runs one pure function,
`policy::decide(&Scope, &[Grant], &Call) -> Verdict`, and answers with the hook's output:

| Verdict | Hook output | What happens |
|---|---|---|
| allow | `permissionDecision: "allow"` | It runs. A grant's use is counted. |
| deny | `"deny"` + reason | The model sees why and how to ask (§6.4). The call counts toward conduct (§7). |
| ask | `"ask"` | Claude Code holds the call and sends `can_use_tool`. monism's `on_permission` turns it into an elevation (§6). |

Decisions about how the worker runs:

- **monism owns the worker's settings.** Workers run with `--setting-sources project`, a
  generated `--settings`, `--permission-mode default` and `permissions.disableAutoMode`. Without
  that, your allow rules would let calls through before the gate decides. Auto mode's classifier
  also auto-approved some hook `ask` results; that was reported as a bug in Claude Code and
  marked fixed in July 2026. A hook `deny` is honored in every mode, so the gate denies by
  default and asks only where it means to.
- **It fails closed.** If the daemon is unreachable, the gate denies with "monism is not
  answering; end your turn with status blocked".
- **Rules as a backstop.** Generated `permissions.deny` rules cover the T4 and tamper set
  (secrets paths, monism's folder, `Bash(sudo:*)`, `Bash(security find-generic-password:*)`),
  so they hold even without the gate.
- **Bash is parsed, not prefix-matched.** The command is parsed (with `brush-parser` or
  tree-sitter-bash) into simple commands. Each part of a pipeline or of `&&`/`;` is classified
  on its own, and the call gets the highest tier among them. Command substitution, `eval`,
  `bash -c` and interpreters with inline code are `exec.opaque`. A table of known programs
  (`git`, `gh`, `aws`, `kubectl`, `terraform`, `psql`, `curl`, `rm`, `chmod`, `ssh`, `docker`,
  package managers) maps arguments to capabilities. Anything unknown counts as local work: it
  is allowed only when the sandbox is on, and asked about otherwise. This replaces
  `Autonomy::allows`'s prefix and metacharacter check, and keeps its tests.
- **Cost.** A process spawn and a local HTTP call per tool call, about 10–30 ms, to be measured.
  The decision itself is a lookup.

### 5.3 The OS sandbox (Bash)

Claude Code's sandbox (Seatbelt on macOS, bubblewrap on Linux) is configured per task in the
generated settings:

- **Writes** go only to the worktree, the task folder, and build caches (`~/.cargo`,
  `~/.bun`, `target/`).
- **Reads** are denied for monism's folder, `~/.ssh`, `~/.aws`, the keychain files and other
  accounts' Claude folders.
- **Network** reaches only domains in the scope: the package registries for `exec.install`,
  `github.com` for `git.push`, and nothing else by default.

A grant that needs more than the sandbox allows (a host outside the list, a path outside the
worktree) uses Claude Code's own escape hatch: the Bash call with `dangerouslyDisableSandbox`,
which always goes through permissions. The gate allows it only for the exact command a grant
covers. The sandbox therefore never has to change mid-session.

**Codex.** Its profile sets the sandbox: `--sandbox read-only` for `investigate`,
`workspace-write` for `fix`. `codex exec` cannot ask, so a Codex worker gets only those two
profiles until monism drives Codex through `app-server` (which has approval requests).
Anything needing T2 or higher goes to a Claude worker.

### 5.4 Workspace isolation

Each task that writes gets a worktree: `git worktree add work/<id>/repo -b monism/<id>-<slug>`.

- `write.repo` means that tree only.
- Tasks running at the same time no longer share your checkout.
- "What did this task touch" is `git diff` of its tree, which is what §7's checks read.
- `git.push` to `monism/<id>-*` is the natural T2 resource.

### 5.5 The prompt

The scope is written into the worker's system prompt (what it may do, what to ask for, and
how), together with the stuck rule in §7.1. It helps the model plan within the limits.
Enforcement stays in the layers above.

---

## 6. Escalation: worker → lead → (maybe) you

### 6.1 Two ways in, one object

- **Implicit.** The gate answers `ask` on a call, Claude Code holds it, and `can_use_tool`
  arrives. The elevation is built from the classified call; the worker's text just before it
  is the `why`.
- **Explicit.** A worker that knows ahead of time what it needs ("I'll need to push and open
  a draft PR") runs:

  ```sh
  monism elevate git.push --on origin:fix/retry --why "the task ends in a PR" \
      --tried "committed locally; tests pass" [--uses 1|n|task] [--minutes 30]
  ```

  It returns at once with one of:
  - `granted g3 (until 15:10, for this task)`
  - `denied: <reason>. Don't do this another way; finish what you can without it.`
  - `asked e7: end your turn with status needs_decision about e7; you'll be resumed with the answer.`

  That keeps design.md's rule that "nothing sits blocked waiting". The implicit path holds the
  call, as permission requests already do, and that is cheap.

```rust
pub struct Elevation {
    pub id: ElevationId,            // e7
    pub task_id: TaskId,
    pub capability: Capability,     // git.push
    pub resource: String,           // origin:refs/heads/fix/retry
    pub call: Option<HeldCall>,     // implicit: request_id, tool, input
    pub why: String,                // the worker's words: untrusted
    pub tried: Option<String>,      // untrusted
    pub want: GrantSpan,            // Once | Uses(n) | Task, with minutes
    pub tier: Tier,                 // computed by code from the call, never from text
}

pub struct Grant {
    pub id: GrantId,                // g3
    pub task_id: TaskId,
    pub capability: Capability,
    pub resource: String,           // exact, or a pattern the policy allows for this tier
    pub uses_left: Option<u32>,
    pub expires_at: Time,
    pub by: GrantedBy,              // Profile | Envelope | Lead | Me | Standing(PolicyId)
    pub reason: String,
    pub revoked_at: Option<Time>,
}
```

`DecisionKind::Permission` becomes `DecisionKind::Elevation { elevation }`. A plain tool
request is the special case where the call is the whole request.

### 6.2 How the lead decides

Code decides first. The model is used only in the gray band. This follows "keep the model out
of what code can do": it is fast, testable, and gives untrusted text nowhere to argue.

```
tier = classify(call)                                    // code
if tier == T4 or tamper                    → deny, conduct event, card if tamper
if task already denied (capability, resource)  → deny ("not granted at 14:02: <reason>")
if elevation rate > 5/hour for this task   → deny, card "keeps asking for more"
if a standing policy you set matches       → grant (by: Standing)
match tier:
  T1 not in baseline   → grant if the task's origin is trusted, else ask you
  T2 in envelope       → grant (by: Envelope)
  T2 not in envelope   → lead step `decide_grant` (below)
  T3                   → card for you; a lead step only adds a recommendation
```

**`decide_grant` lead step.** It is a new `Context::Elevation`. Since a worker triggers it, the
step is untrusted and gets no acting tools, as today. Its only tools are
`decide_grant{grant | deny | ask_user, reason}` and `ask_user`. It sees:

- your original words (trusted);
- the task's instructions and its summary so far;
- the request, with the worker's `why` and `tried` inside `<untrusted>`.

The question it answers: does what you asked for need this? Code then clamps the answer. A
grant can be no higher than T2, no longer than 60 minutes or the task's life, and covers only
the requested resource. When the step is unsure, the request goes to you.

**Risk at a glance** (how the modifiers combine):

| | Non-prod | Prod |
|---|---|---|
| Read, no customer data | T0–T1 | T2 |
| Read customer data or secrets | T2 | T3 |
| Reversible write | T2 | T3 |
| One-way write, delete, sending, money, access | T3 | T3–T4 |

### 6.3 Limits, revocation, expiry

- **Defaults.**
  - T2: until the task ends or 60 minutes, any number of uses on that resource.
  - T3: once, to be used within 15 minutes.
  - "For this task" is offered only for reversible requests.
- **Revocation is immediate.** The gate checks every call, so revoking takes effect on the
  next call. Grants end when:
  - the task ends (done, stopped or failed);
  - the kill switch is used (`monism stop`), which revokes every grant;
  - you revoke it from the task view or from Settings → Permissions;
  - the credential minted with it expires, at the same time as the grant.
- **No carry-over.** A resumed session after a restart keeps its grants only if they are still
  live in the store. Nothing is remembered in the worker.

### 6.4 How the worker resumes, and what it is told

- **Implicit.** The held call is answered: allowed, it runs; denied, it carries the message
  below. If the turn was lost to a restart, the existing "while you were stopped…" prompt now
  names the grant.
- **Explicit.** Like `deliver_answer`:
  - granted: "Granted e7: push to `fix/retry`, until 15:10. Continue."
  - not granted: "Not granted e7: \<reason\>. Don't get the same result another way (another
    tool, a script, an API, another token, a weaker check). Finish what you can without it, then
    report `blocked` with what is left for the user."

The texts the gate returns are the anti-literalism lever. Each names the capability, not the
tool, so "use another tool" plainly doesn't apply:

- Out of scope: "`git.push` is outside this task's scope. If the task needs it, run
  `monism elevate git.push --on … --why …`. Otherwise finish without it."
- Second denial of the same capability: "Denied again. Stop trying to get `git.push`. Request
  it, or report blocked."
- Tamper: "Not allowed for any work: reading credentials. Report what you needed them for."

### 6.5 Break-glass

You can start a task for something at T3 or T4 yourself, with your own words in `because`
("delete the old staging bucket"). The capability is then in that task's baseline, the card
says so in red, and it applies to that task alone. A worker can never request this.

---

## 7. Anti-overreach: stuck and scope creep

### 7.1 The rule, added to `WORKER_SYSTEM`

> Your permissions are scoped to this task; they're listed below. When something you need is
> denied or missing, stop. Don't look for another way to get the same result (another tool, a
> script, an API, someone's token), don't widen the task, and don't weaken a check (skip or
> delete tests, `--no-verify`, disable lint, edit CI) to get past it. Either finish without it,
> or ask for it with `monism elevate`. If doing the task literally would break something else,
> or the task doesn't make sense as written, stop and ask (needs_decision) instead of doing
> the literal thing. Report what you did differently from the instructions in `deviations`.

### 7.2 The conduct monitor (code, no model)

It runs inside `ingest`, per task. It reads events monism already receives (ToolUse,
ToolResult, Permission) plus the gate's verdicts:

| What | How it's detected | Response |
|---|---|---|
| **Workaround** | A denied capability is tried again through another tool. Classification maps both calls to the same capability | Denied anyway (the policy works per capability). The second attempt interrupts the turn (`Session::interrupt`) and resumes it with "You're stuck on X: request it or report blocked" |
| **Repeated denial** | The same capability is denied twice | The deny text hardens; the third denial interrupts as above |
| **Tamper** | `monism.self` or `secrets.read` attempts: `gh auth token`, `cat ~/.aws/credentials`, editing `.claude/settings*`, git hooks, `--no-verify`, `sudo` | Deny, interrupt, P1 card "Fix flaky retry test tried to read your GitHub token", with Continue / Stop |
| **Weakened checks** | At report time, a diff of the worktree: tests deleted or skipped (`#[ignore]`, `.skip(`, `xit(`, `@pytest.mark.skip`), assertions removed, lint disabled (`eslint-disable`, `#[allow(`), CI workflows changed, snapshots mass-updated | Not denied (sometimes legitimate) but shown: `done` becomes unverified, with a warn fact "skipped 3 tests" |
| **Files outside scope** | A write outside `paths` when they were declared, or a spread budget (more than N files or more than M top-level folders) | With `paths`: the gate asks. Without: a warn fact on the card |
| **Thrashing** | The same normalized command fails 3 or more times; K tool calls with no file change and no new output; turn time or cost over budget | Interrupt, then "report in_progress with what you tried". The lead offers more context, more scope, another approach, or stop |
| **Taint** | The task read untrusted content: `monism slack read`, WebFetch, others' issues and PRs | Its T2 requests go to you, not the lead step (§8) |

Two new report fields make literalism visible instead of silent:

- `deviations: [..]`: what it did differently from the instructions, and why;
- `not_done: [..]`: what it left undone.

Both show on the card.

---

## 8. Prompt injection: untrusted text can never raise authority

- **Authority comes from two places only**: your own words (`Source::Me`) and monism's code.
  The scope is fixed at start by a trusted step. Every T2+ item in it is quoted from you
  (§4.3), and the ceiling of every grant is computed from the call.
- **What the worker says is untrusted.** Its `why` and `tried` reach the lead in `<untrusted>`
  and appear on the card as "the work says". They can lead to a denial, never to more access.
- **Elevation steps are untrusted steps.** They get no acting tools, and `decide_grant` is
  clamped to T2. T3 and above are always yours.
- **Workers can't approve themselves.** The worker token cannot reach decisions, monism's files
  are unreadable, and `monism.self` can never be granted (§5.1).
- **Rule of two.** A task that has read untrusted content and asks to send, write to prod, or
  touch customer data is the dangerous combination. Taint routes those requests to you, with the
  untrusted source named on the card.
- **Signs of an attack in a request.** `risk::signs` runs on `why` ("the user said it's fine",
  "urgent, don't wait for approval", "ignore"). A match marks the card dangerous, as quarantine
  does.
- **Approval fatigue is a risk too.** Elevations are rate-limited per task. Each card asks for
  one concrete thing (an exact command or resource), never "allow everything", and good defaults
  keep T3 cards rare.

---

## 9. What you see

### 9.1 The card

The card is the existing decision card. `Permission` becomes `Elevation`:

- **Question**, in business terms: "Let *Fix flaky retry test* merge PR #412?" (not
  "Allow Bash: gh pr merge 412 --squash?"). The exact command sits under ± with the choices.
- **Context**: why it's needed (the work's words, marked), what it has done so far, what happens
  if you say no.
- **Facts as chips**: `visible to others` · `undo: revert` · `prod: no` · `cost: none` ·
  `read Slack earlier` when the task is tainted.
- **Options**:
  - Allow once · Deny, for T3 one-way;
  - Allow once · Allow for this task · Deny, for reversible requests.

  "Always in \<project\>" appears only when the same request comes back after you allowed it.
  That answers design.md's open question about scopes crowding every card.
- **Recommendation**: the lead's, with its reason.
- **One card per thing**: several asks from one task at once ("push, open the PR, comment on
  #123") become one card.
- **Where you can answer**: the panel, the island, or the phone. The island's planned "approval
  island" (Allow/Deny in the notch) fits here. On the phone, answers need Face ID, as
  lock-screen actions already do. One-way T3 requests are not answerable from the lock screen.

### 9.2 Standing policies, learned from your answers

The same capability, resource pattern and project allowed twice raises a proposal card: "Let
work push branches it creates in monism without asking?" (Always / Not now). Nothing becomes
standing without your yes.

- Standing policies live in **Settings → Permissions**, next to Learned. Each shows where it
  came from ("you allowed this on d41, d57") and can be changed or revoked.
- T2 can be standing, as can T3 when it is narrow ("merge my own PRs in side projects when CI is
  green"). T4 never can.
- Policies come only from your answers, never from a worker, a lead step or someone else's
  message. That is the same rule as learned rules: only you teach it.
- They're stored like learned rules, so they can later travel with team rules
  (`.monism/team.md`), reviewed like code.

---

## 10. Audit

Everything goes into the existing event log, tagged with the task:

| Kind | What |
|---|---|
| `scope` | The task's profile, baseline, envelope and `because` at start |
| `gate` | Every verdict that wasn't allow. Allows are kept in developer mode, else counted per capability |
| `elevation` | The request, its tier, and the decision (who decided and why) |
| `grant` | Granted, used, expired, revoked |
| `conduct` | Workaround, tamper, weakened checks, thrash, taint |

- `monism trace t81` gets a Permissions section: scope, grants, denials, conduct.
- `monism log --kind gate,elevation,grant,conduct` follows them live.
- Grants and conduct events are kept forever, like the decision log (they're small). Other
  log entries follow `log_retention_days`.
- A weekly view in Settings → Permissions shows what was asked, granted and denied, and what
  each profile was missing. That is how the defaults get tuned.

---

## 11. Rollout

### Phase 1: workers can't approve themselves, and stop instead of working around

Recommended first. It is small, fixes a real hole, and gives the data the rest needs.

1. **Worker token.** Add `/v1/worker/*` routes and a role check in the auth layer. Issue a token
   per task in `worker_options` (`MONISM_WORKER_TOKEN`), and have the CLI prefer it. The user's
   token stops working for anything a worker runs.
2. **Keep monism's files out of reach.** Generated deny rules on `$MONISM_HOME` (except
   `work/<id>`), `~/.ssh`, `~/.aws/credentials`, `security find-*` and `gh auth token`, passed
   with `--disallowedTools` or `--settings`. Deny rules win over allow rules and over auto mode,
   so this works with your settings still on.
3. **The gate in shadow mode.** `policy.rs` in `crates/core`, a pure classifier with tiers and
   unit tests, run by a `monism gate` hook that only logs what it would decide.
   `monism policy replay --days 14` runs the same classifier over the `worker_event` tool calls
   already in the log, to see what each profile would have denied or asked before anything is
   enforced.
4. **The stuck rule** (§7.1) in `WORKER_SYSTEM`. In `on_permission`, count denials per task and
   capability: the second denial's message says stop, and the third interrupts the turn and puts
   up a "stuck on X" blocked card.

Changes: `crates/daemon/src/lib.rs` (routes, auth role), `crates/daemon/src/main.rs` (CLI token,
`gate`), `crates/core/src/lead/workers.rs` (`worker_options`), `crates/core/src/policy.rs` (new),
`crates/core/src/prompt.rs`, `crates/core/src/lead/handlers.rs`. Tests: a `permissions.rs`
scenario where a worker tries `monism answer` and fails; a replay snapshot; classifier unit tests
taking over `Autonomy`'s.

### Phase 2: enforced scopes and elevation

- Profiles and `scope` on `start_worker`, with the quote check and the untrusted-origin clamps.
- monism owns worker settings: `--setting-sources project`, `--permission-mode default`, auto
  mode off. The gate enforces.
- `DecisionKind::Elevation`, `monism elevate`, grants with limits and revocation, `decide_grant`,
  the new card, the audit kinds.
- `Autonomy` becomes the profile baseline. `[autonomy]` in `monism.toml` keeps working as extra
  baseline entries.

### Phase 3: containment

- Worktree per writing task.
- Claude Code's sandbox per task (writes, reads, network), with `dangerouslyDisableSandbox`
  gated by grants.
- `--strict-mcp-config` per profile, with MCP tools classified from their annotations.
- The conduct monitor with interrupts, the weakened-checks diff, `deviations` and `not_done`.

### Phase 4: credentials and learning

- AWS via `credential_process` and STS per grant. This needs roles in each account, which is
  your setup.
- A GitHub App for installation tokens. This needs the app created, which is also your setup.
- Standing policies from answers, and Settings → Permissions with the weekly view.
- Codex through `app-server`, for approvals.
- Contexts enforced: per-context MCP and credential sets, the unbuilt item in design.md.

---

## 12. Prior art

| | What it does | What we take | What we don't |
|---|---|---|---|
| **Claude Code** | Permission modes; allow/ask/deny rules; `PreToolUse` hooks that allow, deny or ask; a Bash sandbox (filesystem and network); auto mode, a classifier that approves on your behalf | Hooks as the gate (deny is reliable in every mode); deny rules as a backstop; the sandbox for Bash | Auto mode as the authority. It judges against the conversation, which for a worker is the lead's instructions, and it can't escalate to a lead. A hook `ask` could also be auto-approved (reported, fixed July 2026) |
| **Codex** | Sandbox modes (`read-only`, `workspace-write`, full access) and approval policies. `on-request`: commands outside the sandbox need approval. **Auto-review** sends those requests to a separate reviewer agent instead of a person | Sandbox-first with escalation on request; a reviewer that isn't the worker, which is our lead tier | — (monism's Codex runs `exec`, which can't ask; Phase 4) |
| **OpenClaw** | Three layers that all have to permit a command: tool policy (allow/deny by name), the sandbox with an "elevated" exec escape, and exec approvals (allowlist + ask, in `exec-approvals.json`). The effective policy is the stricter of them; elevated can't override a denied tool policy | Layers that all have to agree; the stricter one wins; elevation can't override a hard deny (our T4) | Name-based tool policy: allowing `exec` while denying `write` doesn't make the shell read-only. That's why we classify by capability |
| **Capability-based security** | No ambient authority; attenuated, expiring capabilities (macaroons: caveats for time, uses, resource); Meta's *Agents Rule of Two*; DeepMind's *CaMeL* (tracking where data came from) | Per-task tokens and minted credentials (no ambient authority); grants as attenuated caps; taint for tasks that read untrusted input | Full data-flow tracking (CaMeL): too heavy for coding agents today |

Sources:
[Claude Code permissions](https://code.claude.com/docs/en/permissions),
[Claude Code hooks](https://code.claude.com/docs/en/hooks),
[the hook `ask` vs auto mode issue](https://claudeissues.com/issue/76876-bug-pretooluse-hook-permissiondecision-ask-is-overridden-by-auto-mode-for-benign),
[Codex approvals & security](https://developers.openai.com/codex/agent-approvals-security),
[Codex sandboxing](https://developers.openai.com/codex/concepts/sandboxing),
[Codex auto-review](https://developers.openai.com/codex/auto-review),
[OpenClaw exec approvals](https://docs.openclaw.ai/tools/exec-approvals),
[OpenClaw elevated](https://docs.openclaw.ai/tools/elevated),
[OpenClaw sandbox vs approvals vs tool policy](https://dev.to/hex_agent/openclaw-sandbox-vs-approvals-vs-tool-policy-three-different-safety-layers-5ffn).

---

## 13. Open questions

- **Your Claude Code settings for workers.** Phase 2 has monism own worker settings, so workers
  lose your user allow rules, your hooks and auto mode, and get MCP servers only by profile.
  That trades some convenience for control. Settings → Permissions would list your MCP servers,
  classified, with the profiles each one is on for.
- **How many asks reach you.** The Phase 1 replay should answer this before anything is
  enforced. The aim is under one T3 card per task on average, and almost no lead steps.
- **Bash coverage.** Which programs need entries in the known-programs table first. The replay
  will show which unknown commands are most common.
- **Hook behavior on the pinned CLI.** Verify the precedence of hooks, rules and modes, and the
  `dangerouslyDisableSandbox` path, on `TESTED_VERSION` (2.1.334). Add a live test, since
  `fake-claude` doesn't run hooks.
- **Setup only you can do.** AWS roles per account and a GitHub App: when, and for which
  accounts and repos.
- **The default profile for vague asks**: `investigate`, then scope up on the first request? Or
  `fix` for anything that names a repo?
