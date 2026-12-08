// Made-up data for previews and tests.

import Foundation

extension Brief {
    static var sample: Brief {
        let now = Date.now
        return Brief(
            needsYou: [
                Decision(
                    decisionId: 12,
                    taskId: 31,
                    taskTitle: "Fix the flaky checkout test",
                    project: "storefront",
                    refs: [WorkRef(kind: "pr", provider: "github", id: "#518", url: "https://github.com/example/storefront/pull/518")],
                    kind: DecisionKind(type: "worker_question"),
                    priority: .p1,
                    question: "Retry the flaky test, or skip it for this release?",
                    context: "The checkout test failed 3 of the last 10 runs on main. The release is waiting on CI.",
                    options: ["Retry it", "Skip it"],
                    choices: [
                        Choice(option: "Retry it", does: "Run CI again and keep the test", pros: ["Keeps the coverage"], cons: ["Up to 20 min more"]),
                        Choice(option: "Skip it", does: "Mark it skipped and ship", pros: ["Ships now"], cons: ["A real bug could slip through"], oneWay: false),
                    ],
                    recommendation: "Retry it",
                    recommendationReason: "It passed on the last two runs.",
                    createdAt: now.addingTimeInterval(-900)
                ),
                Decision(
                    decisionId: 13,
                    taskId: 32,
                    taskTitle: "Write up the incident timeline",
                    project: "ops",
                    kind: DecisionKind(type: "permission", tool: "Bash", input: .object(["command": .string("aws logs tail /ecs/cart --since 2h"), "description": .string("Read the cart service's logs from the deploy")])),
                    priority: .p2,
                    question: "Let the worker read the cart service's logs?",
                    options: ["Allow", "Deny"],
                    createdAt: now.addingTimeInterval(-200)
                ),
                Decision(
                    decisionId: 14,
                    project: "ops",
                    kind: DecisionKind(type: "worker_question"),
                    priority: .p2,
                    question: "Which cleanup should I run on the staging database? (1) Delete the test orders older than 30 days, about 41,000 rows. (2) Archive them to S3 first, then delete them. (3) Leave them, and only vacuum.",
                    context: "Staging's disk is 92% full.",
                    options: ["Delete them", "Archive, then delete", "Only vacuum"],
                    recommendation: "Archive, then delete",
                    createdAt: now.addingTimeInterval(-3000)
                ),
            ],
            cards: [
                Card(
                    id: 5,
                    title: "Reply to Sam about the deploy window",
                    body: "Sam asked whether **Friday 4pm** still works for the deploy.",
                    tone: .info,
                    priority: .p2,
                    project: "storefront",
                    reply: ReplyDraft(via: "slack", to: "Sam", place: "#releases", said: "Does Friday 4pm still work for the deploy?", draft: "Yes, Friday 4pm works. I'll post here when it starts.", url: "https://example.slack.com/archives/C1/p1"),
                    source: CardSource(via: "slack", url: "https://example.slack.com/archives/C1/p1", place: "#releases", from: "Sam", fromId: "U0SAM"),
                    createdAt: now.addingTimeInterval(-1800),
                    updatedAt: now.addingTimeInterval(-1800)
                ),
                Card(
                    id: 4,
                    title: "Bumped serde to 1.0.229",
                    body: "All crates build and the tests pass.",
                    tone: .done,
                    taskId: 30,
                    priority: .p3,
                    links: ["https://github.com/example/pico/pull/12", "https://docs.rs/serde/1.0.229"],
                    checks: [Check(name: "cargo test --workspace", status: .pass, summary: "228 passed, 0 failed")],
                    facts: [Fact(label: "CI on main", value: "passing", tone: .ok)],
                    actions: [NextStep(label: "Open a PR", detail: "A PR with the bump, ready to merge", instructions: "Open a PR from the bump branch to main, titled \"Bump serde to 1.0.229\".")],
                    project: "pico",
                    refs: [WorkRef(kind: "pr", provider: "github", id: "#12", repo: "example/pico", url: "https://github.com/example/pico/pull/12", state: .merged)],
                    artifacts: [Artifact(title: "What changed in serde 1.0.229", path: "/tmp/serde.md")],
                    createdAt: now.addingTimeInterval(-7200),
                    updatedAt: now.addingTimeInterval(-3600)
                ),
                Card(
                    id: 3,
                    title: "Error rate up on checkout",
                    body: "5xx went from 0.1% to 2.3% after the 14:02 deploy.",
                    tone: .alert,
                    priority: .p0,
                    facts: [Fact(label: "5xx rate", value: "2.3%", tone: .bad), Fact(label: "Since", value: "14:02", tone: nil)],
                    actions: [
                        NextStep(label: "Roll back the 14:02 deploy", detail: "Back to the build before it", instructions: "Roll the cart service back to the build before 14:02 and watch the 5xx rate for 10 minutes."),
                        NextStep(label: "Scale out the cart service", detail: "Two more tasks while it's looked into"),
                        NextStep(label: "Open the dashboard", url: "https://example.betterstack.com/dashboards/42"),
                    ],
                    project: "production",
                    createdAt: now.addingTimeInterval(-600),
                    updatedAt: now.addingTimeInterval(-300)
                ),
                Card(
                    id: 6,
                    title: "“IT” asks for the AWS root keys",
                    body: "A DM from someone new, urgent, asking you to paste the root keys “for the audit”.",
                    tone: .alert,
                    priority: .p1,
                    source: CardSource(via: "slack", url: "https://example.slack.com/archives/D9/p2", place: "DM", from: "it-helpdesk", fromId: "U0BAD"),
                    danger: "asks for keys under time pressure, from an account you've never talked to",
                    createdAt: now.addingTimeInterval(-2400),
                    updatedAt: now.addingTimeInterval(-2400)
                ),
            ],
            inProgress: [
                TaskLine(taskId: 31, title: "Fix the flaky checkout test", status: .awaitingDecision, summary: "Found the race in the cart fixture", repo: "/code/storefront", lastActivityAt: now.addingTimeInterval(-120)),
                TaskLine(taskId: 32, title: "Write up the incident timeline", status: .running, summary: "Reading the deploy log", repo: "/code/ops", lastActivityAt: now.addingTimeInterval(-30), signalId: 40, situationId: 5),
            ],
            done: [
                TaskLine(taskId: 30, title: "Bump serde", status: .done, summary: "Bumped to 1.0.229; tests pass", repo: "/code/pico", lastActivityAt: now.addingTimeInterval(-3600), proof: "https://github.com/example/pico/pull/12"),
            ],
            blocked: [
                TaskLine(taskId: 29, title: "Rotate the staging keys", status: .blocked, summary: nil, repo: "/code/ops", lastActivityAt: now.addingTimeInterval(-5400), blocker: "Needs access to the staging vault", situationId: 5),
            ],
            later: [
                LaterItem(key: "c2", title: "Review the Q1 roadmap draft", at: now.addingTimeInterval(86400), waitingFor: nil),
                LaterItem(key: "s3", title: "Post the weekly update in #team", at: nil, waitingFor: "a Slack message from Ana"),
            ]
        )
    }
}

extension LeadMessage {
    static var samples: [LeadMessage] {
        let now = Date.now
        return [
            LeadMessage(id: 1, text: "On it: I'm looking at why checkout fails.", createdAt: now.addingTimeInterval(-700), signalId: 40, replyTo: "Why is checkout failing?"),
            LeadMessage(id: 2, text: "It's the **14:02 deploy**: the new cart service times out under load. I put a card up with the numbers, and t32 is writing up the timeline.", createdAt: now.addingTimeInterval(-600), signalId: 40, replyTo: "Why is checkout failing?"),
        ]
    }
}

extension HistoryItem {
    static var samples: [HistoryItem] {
        let now = Date.now
        return [
            HistoryItem(key: "c1", title: "Bumped tokio to 1.54", project: "pico", outcome: "Done", at: now.addingTimeInterval(-1200)),
            HistoryItem(key: "d9", title: "Squash or merge the release PR?", project: "storefront", outcome: "Chose “squash”", at: now.addingTimeInterval(-5400)),
            HistoryItem(key: "c0", title: "Reply to Ana about the offsite", project: nil, outcome: "Sent to Ana", at: now.addingTimeInterval(-90000)),
        ]
    }
}

// MARK: - What Settings and the rest show, made up

extension PicoSettings {
    static let sample = PicoSettings(developer: false, access: .ask, timeZone: "", macTimeZone: "Europe/Kyiv", hold: .standard, autoResume: true,
        reserve: Reserve(percent: 20, priority: .p0, projects: ["storefront"], contexts: ["work"]),
        agentProjects: [AgentProjects(agent: "claude-work", projects: ["ops"])],
        models: Models(lead: ModelChoice(harness: "claude-code", model: "opus", effort: .high), workers: ModelChoice()),
        modelsInUse: Models(lead: ModelChoice(harness: "claude-code", model: "opus", effort: .high), workers: ModelChoice(harness: "claude", effort: .medium)),
        projectSetups: [
            ProjectSetup(project: "storefront", worktrees: true, copy: [".env", ".env.local"], script: "bun install\nbun run db:migrate", landing: .pr),
            ProjectSetup(project: "monorepo", worktrees: false),
        ]
    )
}

extension WorktreeInfo {
    static let samples: [WorktreeInfo] = [
        WorktreeInfo(
            taskId: 84, title: "Fix the login redirect", status: .done, project: "storefront",
            worktree: Worktree(repo: "/Users/me/Developer/storefront", path: "/Users/me/.pico/worktrees/storefront/t84", dir: "/Users/me/.pico/worktrees/storefront/t84",
                               branch: "pico/t84-fix-the-login", base: "main"),
            exists: true, uncommitted: 2, ahead: 3
        ),
        WorktreeInfo(
            taskId: 91, title: "Bump tokio to 1.54", status: .running, project: "pico",
            worktree: Worktree(repo: "/Users/me/Developer/pico", path: "/Users/me/.pico/worktrees/pico/t91", dir: "/Users/me/.pico/worktrees/pico/t91",
                               branch: "pico/t91-bump-tokio", base: "main"),
            exists: true, uncommitted: 0, ahead: 1
        ),
        WorktreeInfo(
            taskId: 77, title: "Draft the release notes", status: .stopped, project: "pico",
            worktree: Worktree(repo: "/Users/me/Developer/pico", path: "/Users/me/.pico/worktrees/pico/t77", dir: "/Users/me/.pico/worktrees/pico/t77",
                               branch: "pico/t77-release-notes", base: "main"),
            exists: false, uncommitted: 0, ahead: 0
        ),
    ]
}

extension AgentsUsage {
    static var sample: AgentsUsage {
        let now = Date.now
        let spent = Spent(steps: 148, tokens: 3_400_000, cachedTokens: 2_900_000, costUsd: 18.42)
        return AgentsUsage(agents: [
            AgentUsage(
                name: "claude", kind: "claude", account: "oleks",
                fiveHour: PlanWindow(used: 0.42, resetsAt: now.addingTimeInterval(2 * 3600 + 60)),
                sevenDay: PlanWindow(used: 0.18, resetsAt: now.addingTimeInterval(4 * 86400 + 60)),
                seenAt: now.addingTimeInterval(-300),
                day: spent,
                week: Spent(steps: 911, tokens: 21_000_000, cachedTokens: 18_000_000, costUsd: 112.07)
            ),
            AgentUsage(
                name: "claude-work", kind: "claude", account: "work",
                fiveHour: PlanWindow(used: 1, resetsAt: now.addingTimeInterval(3600 + 60)),
                seenAt: now.addingTimeInterval(-1200),
                day: Spent(steps: 12, tokens: 240_000, cachedTokens: 100_000, costUsd: 1.9),
                week: Spent(steps: 12, tokens: 240_000, cachedTokens: 100_000, costUsd: 1.9),
                limit: UsageLimit(agent: "claude-work", resetsAt: now.addingTimeInterval(3600 + 60), message: "You've hit your 5-hour limit")
            ),
        ])
    }
}

extension SpendReport {
    static var sample: SpendReport {
        func spend(_ tokens: Int, _ cost: Double, agents: Int, you: Int, waited: Int = 0, system1: Int = 0) -> Spend {
            Spend(
                tokens: tokens, costUsd: cost, steps: tokens / 25_000, agentMs: agents * 60_000, userMs: you * 60_000,
                waitedMs: waited * 60_000, system1Tokens: system1, system1CostUsd: Double(system1) / 1_000_000 * 1.5
            )
        }
        return SpendReport(
            since: Date.now.addingTimeInterval(-7 * 86400),
            total: spend(21_000_000, 112.07, agents: 610, you: 95, waited: 300, system1: 2_100_000),
            projects: [
                SpendItem(kind: "project", id: "pico", title: "pico", spend: spend(14_200_000, 78.4, agents: 420, you: 61, waited: 180, system1: 900_000)),
                SpendItem(kind: "project", id: "lenstica", title: "lenstica", spend: spend(5_100_000, 27.3, agents: 150, you: 22, waited: 120, system1: 400_000)),
                SpendItem(kind: "project", id: "(no project)", title: "(no project)", spend: spend(1_700_000, 6.37, agents: 40, you: 12, system1: 800_000)),
            ],
            refs: [
                SpendItem(kind: "pr", id: "picolayer/pico#518", title: "#518", url: "https://github.com/picolayer/pico/pull/518", spend: spend(3_900_000, 21.6, agents: 95, you: 14, waited: 40)),
            ],
            tasks: [
                SpendItem(
                    kind: "task", id: "t58", title: "Fix flaky ingest test", taskId: 58,
                    spend: spend(2_400_000, 13.1, agents: 64, you: 6, waited: 40),
                    why: SpendWhy(
                        turns: 7, toolCalls: 210, subagents: 3, searches: 22, web: 4, reads: 80, rereads: 31,
                        reruns: 9, edits: 12, errors: 2,
                        signs: ["started 3 subagents", "read files it had already read 31 times", "ran the same commands again 9 times", "sent back 6 times"]
                    )
                ),
            ],
            cards: [
                SpendItem(kind: "card", id: "c95", title: "PR #518 is ready", taskId: 58, cardId: 95, spend: spend(2_500_000, 13.6, agents: 66, you: 9, waited: 40)),
            ],
            unowned: [
                SpendItem(kind: "source", id: "folder:~/Developer", title: "Work in ~/Developer", spend: spend(900_000, 3.2, agents: 30, you: 0)),
                SpendItem(kind: "source", id: "slack:#eng", title: "Slack #eng", spend: spend(1_100_000, 4.1, agents: 25, you: 0, system1: 600_000)),
                SpendItem(kind: "source", id: "message", title: "Your messages", spend: spend(600_000, 2.27, agents: 15, you: 12, system1: 200_000)),
            ]
        )
    }
}

extension Learned {
    static let samples: [Learned] = [
        Learned(id: 1, rule: "Several things one search finds that each need me: a card each.", team: false, learnedAt: .now.addingTimeInterval(-86400 * 3), from: "you said: one card per PR"),
        Learned(id: 2, rule: "Deploys go out from #releases; post there when one starts.", team: true, learnedAt: .now.addingTimeInterval(-86400 * 9)),
    ]
}

extension LifeContext {
    static let samples: [LifeContext] = [
        LifeContext(name: "work", about: "Example Inc.: the storefront and ops repos, Slack, Linear."),
        LifeContext(name: "personal", about: "Home, family, Notion through the ntn CLI."),
    ]
}

extension SlackStatus {
    static var sample: SlackStatus {
        SlackStatus(configured: true, connected: true, team: "Example", teamId: "T0EXAMPLE", user: "oleks", lastEvent: .now.addingTimeInterval(-300), error: nil, channels: ["#incidents"])
    }
}

extension SlackGroup {
    static let samples: [SlackGroup] = [
        SlackGroup(id: "S01", handle: "storefront-team", name: "Storefront team", mine: true, followed: true),
        SlackGroup(id: "S02", handle: "oncall", name: "On call", mine: true, followed: false),
    ]
}

extension WritingStyle {
    static var sample: WritingStyle {
        WritingStyle(
            text: "Short and direct, lowercase starts in DMs. No greetings in threads. Says thanks with a ✅ reaction rather than words. Uses “we” for the team's work.",
            messages: 412,
            learnedAt: .now.addingTimeInterval(-86400 * 2)
        )
    }
}

extension Adversary {
    static let samples: [Adversary] = [
        Adversary(kind: .slackUser, id: "U0SPAM", name: "free-gift-cards", since: .now.addingTimeInterval(-86400 * 20)),
    ]
}

extension Suggestion {
    static let samples: [Suggestion] = [
        Suggestion(kind: .person, label: "Sam Lee", detail: "@sam · Release manager", value: "@sam", avatar: nil),
        Suggestion(kind: .person, label: "Ana Ruiz", detail: "@ana · Design", value: "@ana", avatar: nil),
        Suggestion(kind: .channel, label: "#releases", detail: "Slack channel", value: "C1", avatar: nil),
        Suggestion(kind: .project, label: "storefront", detail: "project · /code/storefront", value: "storefront", avatar: nil),
    ]
}

extension LinkPreview {
    static func sample(_ url: String) -> LinkPreview? {
        guard let u = URL(string: url), let host = u.host() else { return nil }
        if host.contains("github.com") { return nil }
        return LinkPreview(url: url, title: host == "docs.rs" ? "serde 1.0.229 - Docs.rs" : nil, site: host == "docs.rs" ? "Docs.rs" : host, icon: nil)
    }
}

extension HistoryDetail {
    /// A thing from history as it went, made up from its line.
    static func sample(_ key: String, in items: [HistoryItem]) -> HistoryDetail {
        let item = items.first { $0.key == key } ?? HistoryItem(key: key, title: "Something you handled", project: nil, outcome: "Done", at: .now)
        if key.hasPrefix("d") {
            return HistoryDetail(
                item: item,
                decision: DecisionDetail(
                    question: item.title,
                    context: "The release PR has 14 commits; the changelog lists them one by one.",
                    options: ["squash", "merge"],
                    choices: [
                        Choice(option: "squash", does: "One commit on main", pros: ["A clean history"]),
                        Choice(option: "merge", does: "Keep every commit", cons: ["Noisy history"]),
                    ],
                    recommendation: "squash",
                    asked: [Asked(question: "Does squashing lose the co-authors?", answer: "No: GitHub keeps them as trailers.", askedAt: .now.addingTimeInterval(-6000))],
                    answer: "squash",
                    answeredAt: item.at
                ),
                taskId: 27,
                steps: ["tool Bash $ gh pr merge 518 --squash", "turn ended: done"]
            )
        }
        return HistoryDetail(
            item: item,
            card: Card(
                id: Int(key.dropFirst()) ?? 0,
                title: item.title,
                body: "Bumped tokio to **1.54** across the workspace; nothing else changed.",
                tone: .done,
                taskId: 26,
                priority: .p3,
                checks: [Check(name: "cargo test --workspace", status: .pass, summary: "231 passed")],
                facts: [Fact(label: "Crates", value: "7", tone: nil)],
                project: item.project,
                createdAt: item.at.addingTimeInterval(-600),
                updatedAt: item.at
            ),
            taskId: 26,
            steps: ["tool Bash $ cargo update -p tokio", "tool Bash $ cargo test --workspace", "turn ended: done"]
        )
    }
}
