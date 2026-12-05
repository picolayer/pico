// Made-up data for previews and tests.

import Foundation

extension Brief {
    static let sample: Brief = {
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
            ],
            cards: [
                Card(
                    id: 5,
                    title: "Reply to Sam about the deploy window",
                    body: "Sam asked whether **Friday 4pm** still works for the deploy.",
                    tone: .info,
                    priority: .p2,
                    project: "storefront",
                    reply: ReplyDraft(via: "slack", to: "Sam", place: "#releases", said: "Does Friday 4pm still work for the deploy?", draft: "Yes, Friday 4pm works. I'll post here when it starts.", url: nil),
                    source: CardSource(via: "slack", url: "https://example.slack.com/archives/C1/p1", place: "#releases", from: "Sam"),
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
                    checks: [Check(name: "cargo test --workspace", status: .pass, summary: "228 passed, 0 failed")],
                    facts: [Fact(label: "CI on main", value: "passing", tone: .ok)],
                    actions: [NextStep(label: "Open a PR", detail: "A PR with the bump, ready to merge")],
                    project: "monism",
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
                    project: "production",
                    createdAt: now.addingTimeInterval(-600),
                    updatedAt: now.addingTimeInterval(-300)
                ),
            ],
            inProgress: [
                TaskLine(taskId: 31, title: "Fix the flaky checkout test", status: .awaitingDecision, summary: "Found the race in the cart fixture", repo: "/code/storefront", lastActivityAt: now.addingTimeInterval(-120)),
                TaskLine(taskId: 32, title: "Write up the incident timeline", status: .running, summary: "Reading the deploy log", repo: "/code/ops", lastActivityAt: now.addingTimeInterval(-30)),
            ],
            done: [
                TaskLine(taskId: 30, title: "Bump serde", status: .done, summary: "Bumped to 1.0.229; tests pass", repo: "/code/monism", lastActivityAt: now.addingTimeInterval(-3600), proof: "https://github.com/example/monism/pull/12"),
            ],
            blocked: [
                TaskLine(taskId: 29, title: "Rotate the staging keys", status: .blocked, summary: nil, repo: "/code/ops", lastActivityAt: now.addingTimeInterval(-5400), blocker: "Needs access to the staging vault"),
            ],
            later: [LaterItem(key: "c2", title: "Review the Q1 roadmap draft", at: now.addingTimeInterval(86400), waitingFor: nil)],
            notes: [
                Note(
                    id: 1, kind: .todo, title: "Get groceries", status: .open, remindAt: now.addingTimeInterval(5400),
                    entries: [NoteEntry(at: now.addingTimeInterval(-600), by: .user, kind: .said, text: "remind me to get groceries tonight", via: "phone")],
                    createdAt: now.addingTimeInterval(-600), updatedAt: now.addingTimeInterval(-600)
                ),
                Note(
                    id: 2, kind: .idea, title: "Cache the brief per client", status: .open, project: "monism",
                    entries: [
                        NoteEntry(at: now.addingTimeInterval(-7200), by: .user, kind: .said, text: "what if the brief were cached per client"),
                        NoteEntry(at: now.addingTimeInterval(-7000), by: .monism, kind: .event, text: "Started: Research brief caching", taskId: 33),
                        NoteEntry(at: now.addingTimeInterval(-3000), by: .monism, kind: .found, text: "**Research brief caching**: one cache keyed by the brief's hash is enough.", taskId: 33),
                    ],
                    tasks: [33], createdAt: now.addingTimeInterval(-7200), updatedAt: now.addingTimeInterval(-3000)
                ),
            ]
        )
    }()
}

extension LeadMessage {
    static let samples: [LeadMessage] = {
        let now = Date.now
        return [
            LeadMessage(id: 1, text: "On it: I'm looking at why checkout fails.", createdAt: now.addingTimeInterval(-700), signalId: 40, replyTo: "Why is checkout failing?"),
            LeadMessage(id: 2, text: "It's the **14:02 deploy**: the new cart service times out under load. I put a card up with the numbers.", createdAt: now.addingTimeInterval(-600), signalId: 40, replyTo: "Why is checkout failing?"),
        ]
    }()
}

extension HistoryItem {
    static let samples: [HistoryItem] = {
        let now = Date.now
        return [
            HistoryItem(key: "c1", title: "Bumped tokio to 1.54", project: "monism", outcome: "Done", at: now.addingTimeInterval(-1200)),
            HistoryItem(key: "d9", title: "Squash or merge the release PR?", project: "storefront", outcome: "Chose “squash”", at: now.addingTimeInterval(-5400)),
            HistoryItem(key: "c0", title: "Reply to Ana about the offsite", project: nil, outcome: "Sent to Ana", at: now.addingTimeInterval(-90000)),
        ]
    }()
}
