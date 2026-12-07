# Git for agents: what the labs are solving, and how to solve it on git + GitHub

*As of 2026-12-05. Research for pico and for the Amplified monorepo. Nothing was changed in
either codebase.*

## Headline

- **One company has actually left git, and only for one repo.** Anthropic moved its monorepo to
  Scion, a version control system it built itself, with its own code review tool, Antique
  ([Anthropic, 2026-10-13][anthropic]). Anthropic says Scion "is by no means a suitable
  replacement for git for general use": it's meant for "truly enormous monorepos".
- **Everyone else hit the same wall and kept git.**
  - OpenAI rebuilt the server behind its monorepo (Pando). Engineers and agents still run stock
    `git push` and `git fetch` ([OpenAI, 2026-11-02][openai]).
  - Cursor Origin, Entire and GitLab's next-gen SCM all keep the git protocol.
  - What they replace is **GitHub**: the server, the pull request and the review page.
- **The problem is volume.** At Anthropic, merges grew about 12x in four months (≈2,500 a day in
  May to 30,000+ in September). Four things broke, in this order:
  1. **The server:** clones and fetches (read load) and ref updates (write contention).
  2. **Landing:** a merge queue that takes one change at a time can't keep up, and "CI passed"
     stops meaning one tested state of the code.
  3. **Review:** people can't read every diff.
  4. **The record:** the reason for a change lives in an agent session, and the commit doesn't
     keep it.
- **At our size only 2–4 apply, and GitHub shipped the pieces this autumn.**
  - The Amplified monorepo is ~886 MiB packed and merges ~65 PRs a day into `develop`. Anthropic's
    is ~100 GB at 30,000 a day.
  - Our costs are review load, landing every change twice and large diffs, not git.
  - Stacked PRs ([GA 2026-10-06][gh-stacks-ga]), the async merge API
    ([GA 2026-10-01][gh-async-merge]), merge queue and [Claude Approvals][claude-approvals] cover
    them without leaving git.
- **Top 5**, ranked (detail in [section 7](#7-top-5-recommendations)):
  1. Monorepo: approve promotion cherry-picks by machine when they replay an approved change. They
     are 42% of all merged PRs.
  2. Pico: ship a worktree per worker, with landing done by code.
  3. Monorepo: review tiered by risk, with Claude Approvals, observe mode first.
  4. Both: stacked PRs for large agent changes.
  5. Both: record which changes agents made, per project: trailers where the team allows them,
     git notes or labels where it doesn't.

## Contents

1. [What actually happened: confirmed vs rumor](#1-what-actually-happened-confirmed-vs-rumor)
2. [The problems underneath](#2-the-problems-underneath)
3. [What they moved to, and what each solves](#3-what-they-moved-to-and-what-each-solves)
4. [Problem → their approach → our git/GitHub fix](#4-problem--their-approach--our-gitgithub-fix)
5. [The Amplified monorepo](#5-the-amplified-monorepo)
6. [Pico](#6-pico)
7. [Top 5 recommendations](#7-top-5-recommendations)
8. [Sources](#8-sources)

**How this was made.**
- Primary sources were read on 2026-12-05:
  - the engineering posts by Anthropic, OpenAI and GitLab (two posts);
  - Entire's launch post and docs, and Cursor's changelog;
  - GitHub's changelog and docs, the Claude Approvals docs and the Linux kernel's docs.
- Secondary sources are marked *(secondary)*. Vendor numbers are self-reported.
- The monorepo numbers come from `gh` and git, read-only, on 2026-12-05:
  - the PRs merged between 2026-12-02 15:51 and 2026-12-05 17:36 UTC;
  - the last 100 successful PR CI runs;
  - the branch rulesets, `CODEOWNERS`, the workflows and `CLAUDE.md`.
- The pico facts come from this repo and from the worktree-per-worker plan in `docs/design.md`.

## 1. What actually happened: confirmed vs rumor

| Who | What | Leaves git? | Leaves GitHub? | Status |
|---|---|---|---|---|
| **Anthropic** | Scion (version control) + Antique (review) for the monorepo. Seven people built both and migrated in five months ([post][anthropic]) | **Yes**, for the monorepo only | Yes, for that repo | Confirmed, primary |
| **OpenAI** | Pando, a new git *backend* for the monorepo, built with Codex in 10 weeks ([post][openai]) | No: stock git client, fork at `github.com/openai/git` with changes sent upstream | Replaces its old git server | Confirmed, primary |
| **Cursor** | Origin, a git forge "designed for agent scale". Early beta since 2026-08-17. Hosts repos itself or mirrors GitHub ([changelog][origin]) | No | Optional | Confirmed, primary |
| **Entire** (Thomas Dohmke, former GitHub CEO) | Git-compatible forge. *Trails* replace PRs with scores from review agents. *Checkpoints* keep agent sessions next to commits ([launch post][entire]) | No | Yes, that's the pitch | Confirmed, primary (2026-10-26) |
| **GitLab** | Next-gen SCM: the git protocol over a rebuilt backend, with agent APIs. Private beta ([post][gitlab-scale], [post][gitlab-ngscm]) | No | n/a | Confirmed, primary |
| **GitHub** | Stacked PRs GA ([changelog][gh-stacks-ga]); async merge API GA ([changelog][gh-async-merge]) | No | n/a | Confirmed, primary |
| **Pierre** | code.storage: git storage for apps that create repos for their users ([site][pierre]) | No | n/a | Product confirmed. **OpenAI buying Pierre: one aggregator report ([dealroom][pierre-rumor]), no primary source** |

**What's overstated or rumor:**
- **"Anthropic threw away git."** These headlines generalize from one monorepo. Anthropic's own
  advice is for git platforms to offer "comprehensive server-side RPCs like Scion", not for teams
  to leave git. It credits Google's Piper and Meta's Sapling server (Mononoke) as prior art; those
  monorepos never ran on git.
- **"Merge without reading every line" (Entire).** Some coverage says this, but Entire's own words
  don't. Its launch post says a merge should happen "only when the confidence is high, risk is
  low, and all findings are cleared", and human approval stays available as a gate.
- **30,000 merges a day.** The number is self-reported. The Hacker News thread
  ([item][hn], 900 points and 1,014 comments) questioned whether it
  measures productivity or churn.
- **"Large AI startups are leaving git."** No primary source shows this. The startups that make
  noise (Cursor, Entire, Pierre) sell git hosting.

## 2. The problems underneath

### 2.1 Read load: every agent wants a checkout

- **Anthropic** ([post][anthropic]):
  - main's history is "almost 100 GB" and a working copy "over 25 GB";
  - CI alone ran "on the order of 25 million code checkouts per day";
  - fetched naively, that would be "over 600 PB of git traffic per day";
  - shallow clones, sparse checkouts, promisor remotes, blob-stored seeds and "several hundred
    internal git mirrors" all ran out. Mirrors outgrew their disks and memory, and seeds drifted
    behind main as the merge rate rose.
- **OpenAI:** Codex brought "more branches and pushes, more merges, and more fetches and clones".
  Pando now serves "nearly a petabyte of Git data per day" ([post][openai]).
- **GitLab** calls it "the clone tax": "a single agent invocation can involve 5–10 GB of data
  transfer and more than 30 seconds of setup" ([post][gitlab-scale]).
- **Their answer:** ask the server instead of cloning.
  - Scion exposes source control as an API (history, blame, a diff against a merge base), so many
    CI jobs need no local repo at all.
  - GitLab's agent APIs replace "clone-then-diff" with a diff-stat request and "clone-then-blame"
    with a last-commit-for-path lookup ([post][gitlab-ngscm]).

### 2.2 Write contention: pushes queue on one lock

- **OpenAI** ([post][openai]):
  - ref updates were ordered across the whole repo, so pushes to unrelated branches waited on one
    coordination point;
  - the result was "slow fetches and pushes along with failed merges, with reliability at times
    falling below 90%";
  - Pando orders each branch on its own (causal consistency, serializable per ref) and streams
    packs straight to blob storage. Median push latency fell "nearly 5x".
- **Entire's own benchmark** ([ForgeMark][forgemark], vendor-run): GitHub manages 4.7 pushes a
  second, Entire 418.

### 2.3 Landing: the merge queue, and what CI means

- **Anthropic** couldn't keep a single merge lock ([post][anthropic]):
  - "we haven't been able to effectively replicate the industry standard of a global repository
    lock on the merge queue";
  - "What does CI even mean when hundreds or even thousands of changes can merge while tests are
    running?"
- **What they do instead:**
  - no global lock;
  - more "post-merge and pre-deploy automated testing";
  - automated bisect and revert;
  - agents fix the conflicts: "Claude can typically fix these conflicts faster than humans can
    even identify them."

### 2.4 Review: people are the bottleneck

- **Entire:** "The pull request has become an audit log that only the agent reads"
  ([launch post][entire]).
  - Trails show scores computed on every push by review agents (Security, Slop, Human Review
    Required).
  - Per-repo gates decide when a change may merge.
- **Anthropic's Antique** can express "complex semantic constraints on approvals", for example
  comment-only changes vs sensitive logic ([post][anthropic]).
- **Cursor** bought Graphite (stacked PRs, merge queue, AI review) in December 2025 and called
  code review a growing bottleneck ([Cursor][cursor-graphite], [TechCrunch][tc-graphite]).
- **GitHub:** repos using stacks saw "a 9% increase in merged code compared to peers"
  ([changelog][gh-stacks-ga], GitHub's own figure).

### 2.5 Provenance: the reason lives in a session

- **Entire Checkpoints** save, with each commit:
  - the prompts, the transcript and the tool calls;
  - line attribution: which lines came from the agent and which from a person.
  - The commit gets one `Entire-Checkpoint` trailer. The data lives in its own refs
    (`refs/entire/checkpoints/…`), not on the working branch ([glossary][entire-glossary]).
- **GitLab's agent APIs** "attribute every agent action to a specific workflow, model, and token"
  ([post][gitlab-ngscm]).
- **The Linux kernel** asks for `Assisted-by: AGENT_NAME:MODEL_VERSION [TOOL…]` and forbids agents
  from adding `Signed-off-by` ([kernel docs][kernel]).
- **Git has no standard here.** Trailers are free text ([git-interpret-trailers][git-trailers]).

### 2.6 Running agents side by side on one machine

- The labs didn't write about this: their agents run in sandboxes.
- Every agent workbench gives each agent its own git worktree.
- jj workspaces ([jj][jj]) and GitButler's parallel branches ([GitButler][gitbutler],
  [Trigger.dev][trigger-gitbutler]) are the alternatives.

## 3. What they moved to, and what each solves

| Tool | Kind | What it solves | Git? | For us? |
|---|---|---|---|---|
| **Scion + Antique** ([post][anthropic]) | Version control run by the server: commits, merges and history queries happen server-side; review with semantic approval rules | Read load, merges at volume, approval rules by kind of change | No | **No**: not released, and it needs its own review, search and CI |
| **Piper / Sapling + Mononoke** ([Sapling][sapling]) | Google's and Meta's in-house systems; Scion's prior art | The same, at Google and Meta scale | No (the Sapling client can work with git repos) | No |
| **Pando** ([post][openai]) | A new git backend | Read load and push contention | **Yes** | No (internal), but it proves a git server can scale |
| **GitLab next-gen SCM** ([post][gitlab-ngscm]) | A git backend with agent APIs | Clone tax, concurrency, isolating experiments | Yes | We're not on GitLab |
| **Entire** ([launch post][entire]) | Git forge + Trails + Checkpoints | Review load, provenance, push throughput | Yes | Watch it. The Checkpoints idea works in plain git |
| **Cursor Origin** ([changelog][origin], [review][flavio-origin]) | Git forge for agents | GitHub outages, keeping agents next to the repo | Yes | No: beta, no Actions secrets, and a GitHub mirror keeps its CI on GitHub |
| **Graphite** (Cursor) ([site][graphite]) | Stacked PRs, merge queue and AI review on top of GitHub | Review size, landing stacks | Yes | Optional now that GitHub has native stacks |
| **GitHub stacked PRs + `gh stack`** ([docs][gh-stacks-docs], [gh-stack][gh-stack]) | Native to GitHub | Review size. A stack lands through the merge queue as one group, and rebasing a stack keeps its approvals | Yes | **Yes** |
| **GitHub merge queue** ([docs][gh-mq]) | Native to GitHub | A broken trunk from changes that pass alone but fail together | Yes | Only when that costs more than the wait |
| **GitHub async merge API** ([changelog][gh-async-merge]) | Native to GitHub | Merges from automation in busy repos; the only merge API that handles stacks | Yes | **Yes**, for pico's Merge |
| **Claude Approvals** ([docs][claude-approvals], [policy][claude-approvals-policy]) | A required check driven by `.claude/approvals.yml` | Review tiered by risk: who must approve what, and when Claude's review counts | Yes | **Yes**, observe mode first |
| **jj (Jujutsu)** ([jj][jj], [conflicts][jj-conflicts]) | Git-compatible client | Cheap rebases, conflicts that don't block, workspaces, undo through the operation log | Yes (git backend) | Per person, colocated with git. Not a team change |
| **Sapling client** ([Sapling][sapling]) | Meta's client, built around stacks | Stacks | Yes (works with GitHub) | Same as jj |
| **GitButler** ([docs][gitbutler]) | Git client with parallel branches in one working copy, plus Claude Code hooks | Several agents in one checkout | Yes | Not for pico: worktrees are simpler and work with any agent |
| **Git itself** | Partial clone, sparse-checkout, `scalar`, `merge-tree --write-tree`, `replay`, worktrees, notes, trailers ([docs](#8-sources)) | Local read load; merges and rebases without a working copy; provenance | Yes | **Yes**, in pieces (below) |

## 4. Problem → their approach → our git/GitHub fix

| Problem | Their approach | Our fix on git + GitHub | Where |
|---|---|---|---|
| **Clone and fetch load** | Scion: the server answers queries, virtual checkouts, no packfiles. Pando: packs in blob storage, 99% cache hits. GitLab: query instead of clone | **Not our bottleneck** (886 MiB pack). Worktrees share one object store. 36 of the 43 checkouts in the main CI workflow are shallow; the 7 that fetch full history are the ones to watch, and [partial clone][git-partial] (`--filter=blob:none`) keeps history without old file contents. [Sparse-checkout][git-sparse] if the tree grows | Monorepo CI, pico worktrees |
| **Push and ref contention** | Pando: each branch ordered on its own | **Not ours** at ~65 merges a day on GitHub. Automation merges through the async merge API so it doesn't block on slow merges | Pico |
| **One merge at a time; what CI means** | Anthropic: no global lock, testing after merge and before deploy, automated bisect and revert, the agent fixes conflicts | **The monorepo already works this way**: the required check isn't strict, there's no queue, and the suite runs on the deploy tick. Measure how often `develop` breaks before adding a [merge queue][gh-mq]. Pico: rebase, and hand conflicts back to the worker | Both |
| **Review load** | Antique's approval rules; Entire's scores and gates; Graphite's stacks | Claude Approvals tiers; stacked PRs; machine approval for identical promotions | Monorepo; pico's cards |
| **Every change lands twice** | Not an issue at the labs, which run one trunk | Machine-approve cherry-picks identical to an approved `develop` PR. Later: promote a commit, not a PR | Monorepo |
| **Large diffs** | Stacks (Graphite, Sapling, jj) | GitHub stacked PRs + `gh stack`, which supports worktrees and has an agent skill | Both |
| **Provenance** | Entire: `Entire-Checkpoint` trailer + refs. GitLab: attribution per action. Kernel: `Assisted-by` | `Pico-Task` + `Assisted-by` trailers where allowed. Where a team bans credit lines: [git notes][git-notes] or a PR label | Both |
| **Parallel agents on one machine** | Sandboxes; jj workspaces; GitButler | A [git worktree][git-worktree] per worker, plus the repo's own bootstrap hook | Pico |
| **Conflicts between parallel changes** | "Claude can typically fix these conflicts" | [`git merge-tree --write-tree`][git-merge-tree] finds conflicts without touching a checkout; hand them to the worker. [`git replay`][git-replay] (experimental) rebases without a working tree | Pico |

## 5. The Amplified monorepo

### What it does today (measured 2026-12-05, read-only)

- **Volume:**
  - 200 PRs merged into `develop` in 3.1 days, about 65 a day;
  - from opening to merge: median 1.2 h, p75 4.9 h, p90 17.9 h;
  - size: median 402 lines changed, p90 1,595.
- **Every change lands twice:**
  - 146 PRs merged into `main` in the same window. 144 were promotions (91 cherry-picks opened by
    GitHub Actions, 53 opened by hand) and 2 were hotfixes.
  - The `develop` and `main` rulesets both require one code-owner approval and the
    `PR - Merge Gate` check, so each change is approved and gated twice.
  - Promotions are **42% of all merged PRs** (144 of 346).
- **Branch rules:**
  - squash only, linear history, open conversations must be resolved;
  - one required check, `PR - Merge Gate`, *not strict*: a PR doesn't have to be up to date with
    its base;
  - no merge queue;
  - `CODEOWNERS` gives `*` to 26 people, so "code-owner review" means any teammate, except under
    `mobile/` and `landing/`.
- **CI:**
  - PR CI takes 9.5 min at the median and 31 min at p90 (last 100 successful runs);
  - Python tests are sharded;
  - a merge runs no CI;
  - `develop` and `main` deploy on a 20-minute tick, which picks the newest deployable commit and
    gates on its own run of the suite.
- **Agents:**
  - Claude reviews PRs to `develop` that touch code, when they're ready;
  - a workflow implements issues;
  - new worktrees set themselves up (a `post-checkout` hook);
  - tests left the commit hook because fresh agent worktrees made them slow (GH-17080);
  - PRs stay Draft until the Python tests are green.
- **A rule to respect:** no Claude credits in commits or PRs (no `Co-Authored-By: Claude`, no
  `Claude-Session` trailer).
- **Backlog:** 270 open PRs, 137 of them drafts.

**What this means.** The monorepo already lands changes the way Anthropic does: no global lock,
and tests where the deploy is decided. Git isn't the bottleneck. The costs are human approvals
(two per change), large diffs and the open-PR backlog.

### Recommendations

1. **Approve promotion cherry-picks by machine when they replay an approved change.**
   *Effort: S–M. Payoff: ~47 fewer human approvals a day.*
   - **How it works:** a workflow on each promotion PR checks two things:
     - its patch is the same as the `develop` PR's squash commit (`git patch-id --stable`);
     - that `develop` PR was approved.
     
     If both hold, the promotion is approved by machine. A cherry-pick that needed a conflict
     resolved has a different patch, so it still goes to a person.
   - **Two ways to wire it** (both change `main`'s ruleset, so it's a team decision):
     - A bot approval that counts toward `main`'s rule. `CODEOWNERS` can only name users and teams,
       so `main` would drop its code-owner requirement and keep it on `develop`.
     - A Claude Approvals policy as `main`'s required check, if the policy can single out promotion
       PRs. Check the [policy docs][claude-approvals-policy].
   - **First step:** run the check in comment-only mode for a week, to count how many promotions
     would have qualified.
2. **Review tiered by risk, with Claude Approvals.** *Effort: M. Payoff: high.*
   - Claude already reviews every ready PR. [Approvals][claude-approvals] turns that review into a
     policy:
     - docs, test-only changes, generated files and small diffs merge with one person or Claude's
       pass;
     - `cdk/`, IAM, auth, migrations and `.github/workflows/` need two people.
   - Start in `observe` mode, where Claude doesn't approve anything.
   - The docs warn that with auto-merge or a merge queue, a policy that needs no person can merge
     a change without anyone acting.
3. **Stacked PRs for agent changes over ~800 lines.** *Effort: S–M. Payoff: medium.*
   - p90 is 1,595 lines changed.
   - GitHub stacks are GA; `gh stack` supports worktrees and ships an agent skill.
   - A stack lands bottom-up, and rebasing it keeps its approvals ([docs][gh-stacks-docs]).
   - One line in `CLAUDE.md` turns it on for agents.
   - **Check first:** that the cherry-pick workflow promotes the PRs of a merged stack one by one,
     in order.
4. **Measure before adding a merge queue.** *Effort: S to measure.*
   - A queue would add at least one CI run (median 9.5 min, p90 31 min) to every merge.
   - It's worth it only if the deploy tick often finds `develop` red because of two PRs that each
     passed alone.
   - Count the tick runs that failed on a commit whose own PR was green.
   - If that number is high: add `merge_group` to the PR CI triggers, then set build concurrency
     and group size ([docs][gh-mq]).
5. **Know which changes agents wrote, without credit lines.** *Effort: S. Payoff: low for now.*
   - The team bans Claude credits in commits. If you still want to know which changes agents made
     (audits, incident reviews, measuring agent quality), keep it out of the message:
     - a PR label (`agent-authored`) set by the tools that open PRs; or
     - a [git note][git-notes] (`refs/notes/agents`) with the session link.
   - Team decision.

**Not recommended:**
- Leaving GitHub: Origin is in beta, Entire launched in October, and the deploy chain, rulesets
  and Actions all live on GitHub.
- jj or Sapling for the whole team: anyone can use jj colocated with git without the others
  noticing.
- Scion-style infrastructure: we're two to three orders of magnitude below that scale.

## 6. Pico

### Where it stands

- **Workers share one checkout today.** Pico runs workers headless in the user's repo folder
  itself, so two workers in one repo edit the same files and switch each other's branches.
- **The fix is planned.** "A worktree per worker" in `docs/design.md` (drafted, not yet on `main`)
  gives each task:
  - its own worktree and branch;
  - a landing rule per project: `pr`, `direct` (rebase, then fast-forward, by code) or `keep`;
  - cleanup by code, and cards built from git.
- **Pico's own repo:**
  - one developer, alpha;
  - commits go straight to `main` (Conventional Commits, with a `Co-Authored-By: Claude …`
    trailer), and CI runs on every push;
  - docs come in as PRs.

Pico plays the part Antique and Trails play for their teams: it's where changes get reviewed
(cards, not diffs) and what lands them. So the labs' lessons apply to pico more directly than to
the monorepo.

### Recommendations

1. **Ship the worktree plan: it's the local half of this problem.** *Effort: L, already planned.
   Payoff: workers in one repo stop colliding.* Three additions to the plan:
   - **Use the repo's own setup when it has one.** The monorepo's `post-checkout` hook already
     copies `.env*` and runs `uv sync` / `pnpm install` in the background. Pico should detect such
     a hook and wait for it rather than repeat its work. The monorepo's `CLAUDE.md` warns never to
     run `make install` from inside a worktree.
   - **A worktree costs a checkout, not a clone:** it shares the repo's objects. In the monorepo
     that's 29k files, against a full clone of an 886 MiB pack.
   - **For repos with huge trees,** use a sparse checkout per task (cone mode) rather than turning
     worktrees off. The plan lists this as an open question.
2. **Land the way Anthropic does: no lock, conflicts go back to the agent, merges by code.**
   *Effort: M. Payoff: high.*
   - **`direct`:** before offering Merge, run `git merge-tree --write-tree <base> <branch>`. It
     says whether the branch merges cleanly without touching any checkout. On a conflict, give the
     worker a turn with the conflicting files, as planned.
   - **`pr`:** the card's Merge goes through GitHub's async merge API. It's GitHub's recommended
     path, the only one that handles stacks, and it joins the merge queue when a repo has one.
   - **Cards follow the merge queue:** queued, merged, or failed in its group.
3. **Stacks for large tasks.** *Effort: M. Payoff: medium.*
   - When a change in a `pr` project passes a size (~800 lines), the worker splits it into a stack
     with `gh stack`.
   - The card shows the stack as one item, merged bottom-up.
4. **Link commits to tasks, per project.** *Effort: S. Payoff: the reason for a change is one
   `git log` away.*
   - **By default:** a `Pico-Task: t84` trailer, plus `Assisted-by: Claude:claude-opus-5-5`
     in the kernel's format.
   - **Where a team bans credit lines** (the monorepo): pico keeps the link in its store, and
     optionally in a git note on the commit (`refs/notes/pico`). A note changes neither the commit
     nor its message.
   - This gives what Entire's Checkpoints give (the card, the brief, the write-up behind each
     commit) without a new forge.
   - Make it a learned team rule, the way the plan already lets a team's branch rule win.
5. **Show the risk on the done card.** *Effort: M. Payoff: the user reads only the risky diffs.*
   - The card says what kind of change it is: docs only, tests, sensitive paths, size.
   - Low-risk changes get Merge; the rest get the diff first. That's the idea behind Trails and
     Antique, on pico's cards.
   - Where a repo uses Claude Approvals, show its check.
6. **Pico's own repo.** *Effort: S.*
   - Stay on one trunk through the alpha.
   - Once worktrees ship, land worker branches with `direct` (rebase and fast-forward by code, CI
     on push).
   - When a second developer joins: PRs, with Claude Approvals in observe mode.

## 7. Top 5 recommendations

| # | Recommendation | Where | Effort | Payoff | Why this rank |
|---|---|---|---|---|---|
| 1 | **Machine-approve promotion cherry-picks** identical to an approved `develop` PR (patch-id check) | Monorepo | S–M: 1–2 days, plus a ruleset change | ~47 fewer human approvals a day (42% of merged PRs) | Biggest saving for the least work. Real code changes are reviewed exactly as before |
| 2 | **A worktree per worker, with landing done by code**: merge-tree check, conflicts back to the worker, async merge API | Pico | L (the plan exists) | Parallel workers stop colliding; work lands without the user resolving conflicts | Everything else in pico builds on it |
| 3 | **Review tiered by risk, with Claude Approvals**, observe mode first | Monorepo (pico shows it on cards) | M | Low-risk PRs stop waiting; sensitive paths get two people | The biggest long-term review lever, but it needs a team decision and a trial |
| 4 | **Stacked PRs** for changes over ~800 lines (`gh stack`, agent skill) | Both | S–M | Smaller reviews; p90 PR is 1,595 lines | GA and cheap, once the promotion workflow is checked against stacks |
| 5 | **Record which changes agents made, per project**: `Pico-Task` / `Assisted-by` trailers, or notes and labels where credits are banned | Both | S | The reason for a change stays findable; agent quality becomes measurable | Cheap, and it matters more as agents write more of the code |

**Not now:** a merge queue (measure first), leaving GitHub, jj or Sapling for the whole team, a
Scion-style server.

## 8. Sources

**Primary**
- Anthropic, *Redesigning source control at Anthropic*, 2026-10-13 (updated 2026-10-15): [anthropic.com][anthropic]
- OpenAI, *Scaling Git at OpenAI*, 2026-11-02: [openai.com][openai]
- GitLab, *Scaling Git for the agentic software factory*, 2026-10-13: [about.gitlab.com][gitlab-scale]
- GitLab, *Git was built for humans — agents need an upgrade* (next-gen SCM), 2026-08-26: [about.gitlab.com][gitlab-ngscm]
- Entire, *The git forge for agent-human collaboration*, 2026-10-26: [entire.com][entire]; docs [glossary][entire-glossary], [sessions][entire-sessions]; [ForgeMark][forgemark]
- Cursor, *Origin code hosting* changelog, 2026-08-17: [cursor.com][origin]; *Cursor and Graphite*: [cursor.com][cursor-graphite]
- GitHub changelog: [stacked PRs GA][gh-stacks-ga] (2026-10-06), [async merge API GA][gh-async-merge] (2026-10-01); docs: [about stacked PRs][gh-stacks-docs], [gh stack][gh-stack], [merge queue][gh-mq]
- Claude Approvals docs: [overview][claude-approvals], [policy][claude-approvals-policy], [GitHub rules][claude-approvals-rules]
- Linux kernel, *AI Coding Assistants*: [docs.kernel.org][kernel]
- Git docs: [worktree][git-worktree], [partial clone][git-partial], [sparse-checkout][git-sparse], [scalar][git-scalar], [merge-tree][git-merge-tree], [replay][git-replay], [notes][git-notes], [interpret-trailers][git-trailers]
- Hacker News thread on Anthropic's post (900 points, 1,014 comments on 2026-12-05): [news.ycombinator.com][hn]
- Tools: [jj][jj] ([conflicts][jj-conflicts]), [Sapling][sapling], [GitButler Claude Code hooks][gitbutler], [Graphite][graphite], [Pierre code.storage][pierre]

**Secondary**
- TechCrunch on Origin, 2026-08-18: [techcrunch.com][tc-origin]
- Flavio Copes, *What is Cursor Origin?*: [flaviocopes.com][flavio-origin]
- TechCrunch on Cursor buying Graphite, 2025-12-19: [techcrunch.com][tc-graphite]
- InfoQ on Pando, 2026-11-24: [infoq.com][infoq-pando]; on Entire, 2026-11-08: [infoq.com][infoq-entire]
- Trigger.dev on GitButler for parallel agents: [trigger.dev][trigger-gitbutler]
- Dealroom note on OpenAI buying Pierre (unconfirmed): [dealroom.co][pierre-rumor]

[anthropic]: https://www.anthropic.com/engineering/redesigning-source-control
[openai]: https://openai.com/index/scaling-git-at-openai/
[gitlab-scale]: https://about.gitlab.com/blog/scaling-git-for-the-agentic-software-factory/
[gitlab-ngscm]: https://about.gitlab.com/blog/gitlab-next-gen-scm/
[entire]: https://entire.com/blog/the-git-forge-for-agent-human-collaboration
[entire-glossary]: https://docs.entire.com/glossary.md
[entire-sessions]: https://docs.entire.com/guides/sessions/overview.md
[forgemark]: https://github.com/entireio/forgemark
[origin]: https://cursor.com/changelog/origin-code-hosting
[cursor-graphite]: https://cursor.com/blog/graphite
[gh-stacks-ga]: https://github.blog/changelog/2026-10-06-stacked-pull-requests-generally-available
[gh-async-merge]: https://github.blog/changelog/2026-10-01-github-async-merge-api-generally-available
[gh-stacks-docs]: https://docs.github.com/en/pull-requests/get-started/about-stacked-prs
[gh-stack]: https://github.github.com/gh-stack/
[gh-mq]: https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/configuring-pull-request-merges/managing-a-merge-queue
[claude-approvals]: https://code.claude.com/docs/en/approvals
[claude-approvals-policy]: https://code.claude.com/docs/en/approvals-policy
[claude-approvals-rules]: https://code.claude.com/docs/en/approvals-github-rules
[kernel]: https://docs.kernel.org/process/coding-assistants.html
[git-worktree]: https://git-scm.com/docs/git-worktree
[git-partial]: https://git-scm.com/docs/partial-clone
[git-sparse]: https://git-scm.com/docs/git-sparse-checkout
[git-scalar]: https://git-scm.com/docs/scalar
[git-merge-tree]: https://git-scm.com/docs/git-merge-tree
[git-replay]: https://git-scm.com/docs/git-replay
[git-notes]: https://git-scm.com/docs/git-notes
[git-trailers]: https://git-scm.com/docs/git-interpret-trailers
[jj]: https://jj-vcs.github.io/jj/latest/
[jj-conflicts]: https://jj-vcs.github.io/jj/latest/conflicts/
[sapling]: https://sapling-scm.com/
[gitbutler]: https://docs.gitbutler.com/features/ai-integration/claude-code-hooks
[graphite]: https://graphite.dev/
[pierre]: https://code.storage/
[pierre-rumor]: https://app.dealroom.co/news/note/openai-to-buy-pierre-the-code-storage-startup-already-inside-codex-in-a-shot-at-github
[tc-origin]: https://techcrunch.com/2026/08/18/cursor-capitalizes-on-github-frustration-launches-rival-hosting-platform/
[flavio-origin]: https://flaviocopes.com/cursor-origin/
[tc-graphite]: https://techcrunch.com/2025/12/19/cursor-continues-acquisition-spree-with-graphite-deal
[infoq-pando]: https://infoq.com/news/2026/11/openai-git-pando
[infoq-entire]: https://infoq.com/news/2026/11/entire-git-forge-coding-agents
[trigger-gitbutler]: https://trigger.dev/blog/parallel-agents-gitbutler
[hn]: https://news.ycombinator.com/item?id=50073633
