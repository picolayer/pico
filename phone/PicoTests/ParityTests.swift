// What the iPhone does that the Mac did first (docs/features.md): the rest of the API's JSON,
// @mentions, links read as what they are, Markdown tables and task links, how cards group, and
// each action, run on made-up data.

import Foundation
import Testing
import UIKit
@testable import Pico

struct SpendTests {
    @Test func whereItWentDecodesAsTheMacSaysIt() throws {
        let r = try Wire.decoder.decode(SpendReport.self, from: Data(#"""
        {"since":"2026-12-01T09:00:00.000Z",
         "total":{"tokens":2000000,"cost_usd":12.4,"steps":40,"agent_ms":1500000,"user_ms":240000,"waited_ms":3900000,"system1_tokens":500000,"system1_cost_usd":0.5},
         "projects":[{"kind":"project","id":"pico","title":"pico","spend":{"tokens":1500000,"cost_usd":9.1,"steps":30,"agent_ms":1500000,"user_ms":240000,"waited_ms":0,"system1_tokens":100000,"system1_cost_usd":0.1}}],
         "refs":[{"kind":"pr","id":"picolayer/pico#518","title":"#518","url":"https://github.com/picolayer/pico/pull/518","spend":{"tokens":1,"cost_usd":0,"steps":1,"agent_ms":0,"user_ms":0,"waited_ms":0,"system1_tokens":0,"system1_cost_usd":0}}],
         "tasks":[{"kind":"task","id":"t151","title":"AES benchmark","task_id":151,"spend":{"tokens":900000,"cost_usd":5,"steps":7,"agent_ms":0,"user_ms":0,"waited_ms":0,"system1_tokens":0,"system1_cost_usd":0},
                   "why":{"turns":7,"tool_calls":80,"subagents":3,"searches":4,"web":0,"reads":30,"rereads":12,"reruns":0,"edits":5,"errors":0,"signs":["started 3 subagents","sent back 6 times"]}}],
         "unowned":[{"kind":"source","id":"slack:#eng","title":"Slack #eng","spend":{"tokens":400000,"cost_usd":2,"steps":4,"agent_ms":0,"user_ms":0,"waited_ms":0,"system1_tokens":200000,"system1_cost_usd":1}}],
         "cards":[{"kind":"card","id":"c40","title":"PR ready","task_id":12,"card_id":40,"spend":{"tokens":1,"cost_usd":0,"steps":1,"agent_ms":0,"user_ms":0,"waited_ms":0,"system1_tokens":0,"system1_cost_usd":0}}]}
        """#.utf8))
        #expect(r.total.system1Percent == 25)
        #expect(r.total.waitedMs == 3_900_000)
        #expect(r.cards.first?.cardId == 40 && r.cards.first?.taskId == 12)
        #expect(SpendBy.refs.items(r).first?.url == "https://github.com/picolayer/pico/pull/518")
        // As the Mac says it.
        #expect(SpendRow.times(r.total) == "agents 25m · you 4m · waited on you 1h 05m · 25% System-1")
        #expect(SpendRow.times(r.projects[0].spend, id: nil) == "agents 25m · you 4m · 7% System-1")
        #expect(SpendRow.duration(12_000) == "12s")
        #expect(r.tasks.first?.why?.subagents == 3)
        #expect(r.tasks.first?.why?.signs == ["started 3 subagents", "sent back 6 times"])
        // What had no project, by what started it, as the Mac says it.
        #expect(r.unowned?.first?.title == "Slack #eng")
        #expect(SpendRow.each(r.unowned![0].spend) == "4 steps, 100.0k tokens each")
    }

    @MainActor @Test func yourTimeIsReadingAnOpenCardAndWritingBetweenKeystrokes() throws {
        var t = Date(timeIntervalSince1970: 1_000_000)
        var said: [Attention] = []
        let clock = AttentionClock(now: { t }) { said.append($0) }
        clock.look(AttentionTarget(cardId: 4))
        t += 30
        clock.look(AttentionTarget(cardId: 4))
        t += 3 * AttentionClock.readMax
        clock.look(nil)
        for _ in 0..<10 {
            clock.typed()
            t += 0.5
        }
        t += 4 * AttentionClock.typingGap
        clock.typed()
        clock.wrote(AttentionTarget(signalId: 7))
        clock.wrote(AttentionTarget(signalId: 8))
        #expect(said == [
            Attention(kind: .read, ms: 600_000, cardId: 4, device: "iphone"),
            Attention(kind: .write, ms: 4_500, signalId: 7, device: "iphone"),
        ])
        let sent = String(decoding: try Wire.encoder.encode(said[1]), as: UTF8.self)
        #expect(sent.contains(#""signal_id":7"#) && sent.contains(#""kind":"write""#) && !sent.contains("card_id"))
    }
}

struct MoreWireTests {
    @Test func settingsUsageAndHistoryDecode() throws {
        let settings = try Wire.decoder.decode(PicoSettings.self, from: Data(#"{"developer":true,"access":"lead"}"#.utf8))
        #expect(settings == PicoSettings(developer: true, access: .lead))
        let zoned = try Wire.decoder.decode(PicoSettings.self, from: Data(#"{"developer":false,"access":"ask","time_zone":"Asia/Tokyo","mac_time_zone":"Europe/Kyiv"}"#.utf8))
        #expect(zoned.timeZone == "Asia/Tokyo" && zoned.macTimeZone == "Europe/Kyiv")
        // A change that doesn't touch the zone doesn't send one: the Mac keeps it.
        let sent = String(decoding: try Wire.encoder.encode(PicoSettings(developer: true, access: .ask)), as: UTF8.self)
        #expect(!sent.contains("time_zone"))

        let usage = try Wire.decoder.decode(AgentsUsage.self, from: Data(#"""
            {"agents":[
              {"name":"claude-work","kind":"claude","account":"work","five_hour":{"used":1.0,"resets_at":"2026-12-07T15:00:00Z"},"seven_day":null,"seven_day_overage":null,"seen_at":null,
               "day":{"steps":0,"tokens":0,"cached_tokens":0,"cost_usd":0},"week":{"steps":0,"tokens":0,"cached_tokens":0,"cost_usd":0},
               "limit":{"agent":"claude-work","resets_at":null,"since":"2026-12-07T10:00:00Z","message":"limit","queued":[],"tried_at":null}},
              {"name":"claude","kind":"claude","account":"oleks","five_hour":{"used":0.42,"resets_at":null},"seven_day":{"used":0.61,"resets_at":null},"seven_day_overage":null,"seen_at":"2026-12-07T10:00:00.5Z",
               "day":{"steps":3,"tokens":1000,"cached_tokens":800,"cost_usd":0.5},"week":{"steps":3,"tokens":1000,"cached_tokens":800,"cost_usd":0.5},"limit":null},
              {"name":"codex","kind":"codex","account":null,"five_hour":null,"seven_day":null,"seven_day_overage":null,"seen_at":null,
               "day":{"steps":0,"tokens":0,"cached_tokens":0,"cost_usd":0},"week":{"steps":0,"tokens":0,"cached_tokens":0,"cost_usd":0},"limit":null}
            ]}
            """#.utf8))
        #expect(usage.working?.name == "claude", "the first Claude account with usage and a plan")
        #expect(usage.percentLeft == 39, "what the tighter window leaves")
        // Around the gear: how much is used, by default, or how much is left (Settings → Usage).
        #expect(UsageRing.short(usage, shows: .used) == "61% used")
        #expect(UsageRing.short(usage, shows: .left) == "39% left")
        #expect(UsageRing.spoken(usage) == "Usage: 61% used")
        #expect(!usage.allOut)
        #expect(usage.backAt == nil, "usage left")

        // All used: how long until it's back, not "100%".
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        var full = usage
        full.agents[1].fiveHour = PlanWindow(used: 1, resetsAt: now.addingTimeInterval(2 * 3600 + 10 * 60))
        #expect(full.backAt == now.addingTimeInterval(2 * 3600 + 10 * 60))
        #expect(UsageRing.short(full, shows: .used, now: now) == "Back in 2h 10m")
        #expect(UsageRing.spoken(full, now: now) == "Usage: all used, back in 2h 10m")
        // Every account out: when the first is back.
        full.agents[0].limit?.resetsAt = now.addingTimeInterval(45 * 60)
        full.agents[1].limit = UsageLimit(agent: "claude", resetsAt: now.addingTimeInterval(3 * 86400), message: "limit")
        #expect(UsageRing.spoken(full, now: now) == "Out of usage, back in 45m")
        #expect(AgentsUsage.until(now.addingTimeInterval(3 * 86400 + 3600), now: now) == "3d 1h")
        #expect(AgentsUsage.until(now.addingTimeInterval(5), now: now) == "1m")

        let detail = try Wire.decoder.decode(HistoryDetail.self, from: Data(#"""
            {"item":{"key":"d9","title":"Squash or merge?","project":"storefront","outcome":"Chose “squash”","at":"2026-12-07T10:00:00Z"},
             "card":null,
             "decision":{"question":"Squash or merge?","context":null,"options":["squash","merge"],"choices":[],"recommendation":"squash","asked":[],"answer":"squash","answered_at":"2026-12-07T10:00:00Z"},
             "task_id":27,"steps":["tool Bash $ gh pr merge 518 --squash"]}
            """#.utf8))
        #expect(detail.decision?.answer == "squash")
        #expect(detail.steps.count == 1)
        #expect(detail.item.symbol == "arrow.triangle.branch")
    }

    @Test func slackSuggestionsAndTheRestDecode() throws {
        let slack = try Wire.decoder.decode(SlackStatus.self, from: Data(##"{"configured":true,"connected":true,"team":"Example","team_id":"T1","user":"oleks","last_event":"2026-12-07T10:00:00Z","error":null,"channels":["#incidents"]}"##.utf8))
        #expect(slack.teamId == "T1" && slack.channels == ["#incidents"])
        let suggestions = try Wire.decoder.decode([Suggestion].self, from: Data(#"[{"kind":"person","label":"Sam Lee","detail":"@sam","value":"@sam","avatar":null}]"#.utf8))
        #expect(suggestions.first?.kind == .person)
        let none = try Wire.decoder.decode(LinkPreview?.self, from: Data("null".utf8))
        #expect(none == nil)
        let learned = try Wire.decoder.decode([Learned].self, from: Data(#"[{"id":1,"rule":"A card each","team":false,"learned_at":"2026-12-07T10:00:00Z","from":"you said so"}]"#.utf8))
        #expect(learned.first?.from == "you said so")
        let adversaries = try Wire.decoder.decode([Adversary].self, from: Data(#"[{"kind":"slack_user","id":"U1","name":"spam","since":"2026-12-07T10:00:00Z"}]"#.utf8))
        #expect(adversaries.first?.kind == .slackUser)
        let attachment = try Wire.decoder.decode(Attachment.self, from: Data(#"{"id":"a1","name":"photo.jpg","path":"/x/photo.jpg","mime":"image/jpeg","size":1234}"#.utf8))
        #expect(attachment.size == 1234)
    }

    @Test func aCardSaysItsDangerItsRefsStateAndWhatStartedIt() throws {
        let json = #"""
            {"id":6,"title":"t","body":null,"tone":"alert","task_id":null,"priority":"P1","signal_id":40,"keep":true,
             "refs":[{"kind":"pr","provider":"github","id":"#12","repo":"example/pico","url":"https://github.com/example/pico/pull/12","state":"merged"}],
             "actions":[{"label":"Open a PR","taken":{"task_id":3,"status":"done","at":"2026-12-07T10:00:00Z"}}],
             "source":{"via":"slack","url":null,"place":"DM","from":"it","from_id":"U0BAD","channel":"D1"},
             "danger":"asks for keys","by":"lead","created_at":"2026-12-07T10:00:00Z","updated_at":"2026-12-07T10:00:00Z"}
            """#
        let card = try Wire.decoder.decode(Card.self, from: Data(json.utf8))
        #expect(card.danger == "asks for keys" && card.keep && card.signalId == 40)
        #expect(card.refs.first?.state == .merged)
        #expect(card.refs.first?.spoken == "GitHub PR #12 in example/pico, merged")
        #expect(card.source?.fromId == "U0BAD")
        #expect(card.actions.first?.taken?.at != nil)
    }

    @Test func aReplyOnItsWayOrThatDidntGoDecodes() throws {
        let json = #"""
            {"needs_you":[],"cards":[],"in_progress":[],"done":[],"blocked":[],
             "sending":[{"id":8,"title":"Anna: deploy?","body":null,"tone":"info","task_id":null,"priority":"P1",
               "reply":{"via":"slack","to":"Anna","place":"#eng","said":"deploy?","draft":"Yes.","url":null,"channel":"C01","thread_ts":null,"sent_at":null,
                        "edited":"Yes, at 2.","sends_at":"2026-12-08T10:00:05Z","failed":"Slack said no: channel_not_found"},
               "by":"lead","created_at":"2026-12-08T10:00:00Z","updated_at":"2026-12-08T10:00:00Z"}]}
            """#
        let brief = try Wire.decoder.decode(Brief.self, from: Data(json.utf8))
        let reply = try #require(brief.sending.first?.reply)
        #expect(reply.edited == "Yes, at 2.")
        #expect(reply.sendsAt == ISO8601DateFormatter().date(from: "2026-12-08T10:00:05Z"))
        #expect(reply.failed == "Slack said no: channel_not_found")
        // From a Mac that sends at once: nothing on its way.
        let older = try Wire.decoder.decode(Brief.self, from: Data(#"{"needs_you":[],"cards":[],"in_progress":[],"done":[],"blocked":[]}"#.utf8))
        #expect(older.sending.isEmpty)
    }

    @Test func aPermissionRequestSaysWhatItWouldRun() throws {
        let kind = try Wire.decoder.decode(DecisionKind.self, from: Data(#"{"type":"permission","request_id":"r1","tool":"Bash","input":{"command":"cargo clean","description":"Free disk space"}}"#.utf8))
        #expect(kind.call == "$ cargo clean")
        #expect(kind.reason == "Free disk space")
        let edit = DecisionKind(type: "permission", tool: "Edit", input: .object(["file_path": .string("/code/a.rs")]))
        #expect(edit.call == "Edit /code/a.rs")
        #expect(DecisionKind(type: "worker_question").call == nil)
    }

    @Test func aReplySaysWhoItGoesTo() {
        let reply = ReplyDraft(via: "slack", to: "Sam", place: "#releases", said: "?", draft: "Yes", url: "https://x.slack.com/archives/C1/p1")
        #expect(reply.recipient == "Sam in #releases" && reply.reactable)
        let dm = ReplyDraft(via: "slack", to: "Ken", place: "DM", said: "?", draft: "Yes", url: nil)
        #expect(dm.recipient == "Ken" && !dm.reactable, "a DM is just who it's to; no link, no reaction")
        let post = ReplyDraft(via: "slack", to: "#general", place: "#general", said: "", draft: "Hi", url: "https://x")
        #expect(post.isChannelPost && !post.reactable, "a new message can't be reacted to")
    }
}

struct MentionTests {
    @Test(arguments: [
        ("hi @sa", "@sa"), ("look at #51", "#51"), ("~/Doc", "~/Doc"), ("in storef", "storef"),
    ])
    func theWordBeingTypedIsWorthSuggestingFor(text: String, word: String) {
        #expect(TypedWord.last(in: text)?.text == word)
    }

    @Test(arguments: ["hi @sam ", "ok", "a #", "it's 42", "", "@"])
    func otherWordsAreNot(text: String) {
        #expect(TypedWord.last(in: text) == nil)
    }

    @Test func aSuggestionGoesInAsTheMacSendsIt() throws {
        let person = Suggestion(kind: .person, label: "Sam Lee", detail: nil, value: "@sam", avatar: nil)
        let word = try #require(TypedWord.last(in: "ask @sa"))
        #expect(Mentions.take(person, for: word, in: "ask @sa").text == "ask Sam Lee (@sam on Slack) ")

        let channel = Suggestion(kind: .channel, label: "#releases", detail: nil, value: "C1", avatar: nil)
        let hash = try #require(TypedWord.last(in: "post in #rel"))
        #expect(Mentions.take(channel, for: hash, in: "post in #rel").text == "post in #releases (Slack channel C1) ")

        let folder = Suggestion(kind: .path, label: "Documents/", detail: nil, value: "/Users/me/Documents/", avatar: nil)
        let path = try #require(TypedWord.last(in: "read ~/Doc"))
        let into = Mentions.take(folder, for: path, in: "read ~/Doc")
        #expect(into.text == "read ~/Documents/" && into.more, "a folder: keep going into it")
    }

    @Test func prsAndIssuesOnTheCardsAreSuggestedWithoutAsking() throws {
        let word = try #require(TypedWord.last(in: "about #5"))
        let found = Mentions.refs(word, in: .sample)
        #expect(found.map(\.label) == ["#518"])
        #expect(found.first?.value == "https://github.com/example/storefront/pull/518")
        #expect(Mentions.fitting([Suggestion(kind: .person, label: "Sam", detail: nil, value: "@sam", avatar: nil)], for: TypedWord.last(in: "sam")!).isEmpty,
                "people only after @")
    }
}

struct LinkTests {
    @Test(arguments: [
        ("https://github.com/example/storefront/pull/518", "#518", LinkName.Kind.pr),
        ("https://github.com/example/storefront/issues/7", "#7", .issue),
        ("https://linear.app/acme/issue/eng-12/fix-it", "ENG-12", .linear),
        ("https://acme.atlassian.net/browse/ops-3", "OPS-3", .jira),
        ("https://acme.slack.com/archives/C1/p123", "Slack thread", .slack),
        ("https://uptime.betterstack.com/team/1/incidents/987", "#987", .incident),
        ("https://us-east-1.console.aws.amazon.com/lambda/home#/functions/cart-api", "cart-api", .aws),
    ])
    func linksToWorkAreNamed(url: String, text: String, kind: LinkName.Kind) throws {
        let name = try #require(LinkName.of(url))
        #expect(name.text == text && name.kind == kind)
    }

    @Test func anyOtherPageIsItsSiteAndPath() {
        #expect(LinkName.of("https://docs.rs/serde") == nil)
        #expect(LinkName.short("https://www.example.com/") == "example.com")
        #expect(LinkName.short("https://docs.rs/serde/1.0.229") == "docs.rs/serde/1.0.229")
        #expect(LinkName.short("https://example.com/a/very/long/path/that/goes/on/and/on/forever").hasSuffix("…"))
        #expect(LinkRow.decode("data:image/png;base64,aGk=") == Data("hi".utf8))
    }

    @Test func aLinkInWhatPicoSaysOpensItsTaskCardOrDecision() throws {
        #expect(Route(try #require(URL(string: "pico://task/24"))) == .task(24))
        #expect(Route(try #require(URL(string: "pico://card/5"))) == .card(5))
        #expect(Route(try #require(URL(string: "pico://ask"))) == nil)
        #expect(Route(try #require(URL(string: "https://example.com/task/3"))) == nil)
    }
}

struct MarkdownMoreTests {
    @Test func tablesRulesAndNestedLists() throws {
        let blocks = MarkdownBlock.parse("| Crate | Before | After |\n|---|:-:|--:|\n| serde | 1 | 2 |\n\n---\n- a\n  - b")
        guard case .table(let table) = blocks[0].kind else {
            Issue.record("expected a table, got \(blocks[0].kind)")
            return
        }
        #expect(table.header == ["Crate", "Before", "After"])
        #expect(table.aligns == [.leading, .center, .trailing])
        #expect(table.rows == [["serde", "1", "2"]])
        #expect(blocks[1].kind == .rule)
        #expect(blocks[2].indent == 0 && blocks[3].indent == 1)
    }

    @Test func bareLinksAreNamedButNotInCodeOrLinks() {
        #expect(Inline.linkBare("see https://github.com/a/b/pull/9.") == "see [#9](https://github.com/a/b/pull/9).")
        #expect(Inline.linkBare("`https://x.dev`") == "`https://x.dev`", "code stays code")
        #expect(Inline.linkBare("[docs](https://x.dev)") == "[docs](https://x.dev)", "a link stays itself")
    }

    @Test func phoneNumbersAreLinksToCall() {
        #expect(Inline.linkPhones("cell: +1 (415) 555-0134.") == "cell: [+1 (415) 555-0134](tel:+14155550134).")
        #expect(Inline.linkPhones("[+44 7700 900123](tel:+447700900123)") == "[+44 7700 900123](tel:+447700900123)", "Slack's stays itself")
        #expect(Inline.linkPhones("+1 to that") == "+1 to that")
    }

    @Test func feedbackOnCardsReadsAsTheMacSendsIt() throws {
        let json = #"[{"id":2,"at":"2026-12-09T10:00:00Z","about":"c5","title":"Bump serde","said":"say which crate","addressed_at":"2026-12-09T11:00:00Z","addressed":"named now"}]"#
        let all = try Wire.decoder.decode([CardFeedback].self, from: Data(json.utf8))
        #expect(all.first?.about == "c5")
        #expect(all.first?.addressed == "named now")
        #expect(all.first?.addressedAt != nil)
    }

    @Test func taskIdsPicoKnowsAreLinked() {
        #expect(Inline.linkTasks("t24 and t25 failed", known: [24]) == "[t24](pico://task/24) and t25 failed")
        #expect(Inline.linkTasks("see `t24`, report.t24, v1/t24", known: [24]) == "see `t24`, report.t24, v1/t24")
    }
}

struct GroupingTests {
    @MainActor @Test func mostUrgentFirstDecisionsFirstInALevelAndQuarantineLast() {
        let inbox = InboxSettings(defaults: UserDefaults(suiteName: "inbox-test-\(UUID())")!)
        let brief = Brief.sample
        let groups = inbox.arrange(brief, isNew: { _ in false })
        // As on the Mac: one group, urgency first, and in each level its decisions first.
        #expect(groups.first?.title == "")
        let rows = groups.first?.items ?? []
        #expect(rows.count == brief.needsYou.count + brief.cards.count - 1)
        for (a, b) in zip(rows, rows.dropFirst()) {
            #expect(a.priority <= b.priority)
            if a.priority == b.priority { #expect(!(a.kind != .decision && b.kind == .decision)) }
        }
        #expect(groups.last?.title == "Quarantine")
        #expect(groups.last?.items.map(\.key) == ["c6"])

        inbox.display.groupBy = .priority
        let levels = inbox.arrange(brief, isNew: { _ in false })
        #expect(levels.dropLast().map(\.title) == levels.dropLast().compactMap(\.level).map { inbox.priorities.name($0) })
        for group in levels where group.level != nil {
            #expect(group.items.allSatisfy { inbox.priorities.level($0.priority) == group.level })
        }
    }

    @MainActor @Test func findingShowsCardsWithEveryWordTyped() {
        let inbox = InboxSettings(defaults: UserDefaults(suiteName: "inbox-test-\(UUID())")!)
        let brief = Brief.sample
        let keys = { inbox.arrange(brief, isNew: { _ in false }).flatMap(\.items).map(\.key) }
        let all = keys().count
        inbox.query = "sam deploy"
        #expect(keys() == ["c5"], "the reply to Sam about the deploy window")
        inbox.query = "SAM"
        #expect(keys().contains("c5"), "any case")
        inbox.query = "nothing has this"
        #expect(keys().isEmpty)
        inbox.query = ""
        #expect(keys().count == all)
    }

    @MainActor @Test func anAttachmentKeepsACopyToPreview() {
        let url = PendingAttachment.keep(Data("hello".utf8), name: "notes.md", id: UUID())
        #expect(url?.lastPathComponent == "notes.md")
        #expect(url.flatMap { try? String(contentsOf: $0, encoding: .utf8) } == "hello")
        if let url { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
    }

    @MainActor @Test func priorityLevelsShowTogetherWithFewer() {
        var p = Priorities()
        #expect([Priority.p0, .p1, .p2, .p3].map(p.level) == [0, 1, 2, 3])
        p = Priorities(count: 3, icons: Priorities.defaultIcons(3))
        #expect([Priority.p0, .p1, .p2, .p3].map(p.level) == [0, 1, 1, 2])
        #expect(p.names == ["Urgent", "Normal", "Low"])
        p = Priorities(count: 2, icons: Priorities.defaultIcons(2))
        #expect([Priority.p0, .p1, .p2, .p3].map(p.level) == [0, 1, 1, 1])
    }

    @MainActor @Test func filtersAndUnreadOnlyHideWhatTheyDontPick() {
        let inbox = InboxSettings(defaults: UserDefaults(suiteName: "inbox-test-\(UUID())")!)
        let brief = Brief.sample
        let all = brief.needsYou.count + brief.cards.count
        let count = { inbox.arrange(brief, isNew: { $0 == "c3" }).reduce(0) { $0 + $1.count } }
        #expect(count() == all)
        inbox.display.unreadOnly = true
        #expect(count() == 1)
        #expect(inbox.arrange(brief, isNew: { _ in false }, keep: "c3").flatMap(\.items).map(\.key) == ["c3"], "the open card stays")
        inbox.display.unreadOnly = false
        inbox.toggle(kind: .decision)
        #expect(inbox.arrange(brief, isNew: { _ in false }).flatMap(\.items).allSatisfy { $0.kind == .decision })
        inbox.priorities = Priorities(count: 3, icons: Priorities.defaultIcons(3))
        inbox.toggle(level: 0)
        inbox.priorities = Priorities()
        #expect(inbox.filters.priority.isEmpty, "a different count drops the levels picked")
    }

    /// As on the Mac: with unread first, a card you open keeps its place until it closes.
    @MainActor @Test func anOpenCardKeepsItsPlaceUntilItCloses() {
        let model = AppModel(link: nil)
        var brief = Brief.sample
        let base = Int.random(in: 100_000...900_000)
        for n in 0..<2 {
            var c = brief.cards[0]
            c.id = base + n
            c.priority = .p0
            brief.cards.insert(c, at: n)
        }
        model.brief = brief
        let inbox = InboxSettings.shared
        let was = inbox.display
        defer { inbox.display = was }
        inbox.display.unreadFirst = true
        let (a, b) = ("c\(base)", "c\(base + 1)")
        let keys = { model.order().map(\.key) }
        let before = keys()
        #expect(before.firstIndex(of: a)! < before.firstIndex(of: b)!)
        model.markOpened(a)
        #expect(keys() == before, "read now, but it stays while open")
        model.closed(a)
        #expect(keys().firstIndex(of: a)! > keys().firstIndex(of: b)!, "closed, it goes with the read")
    }

    @MainActor @Test func involvedFindsCardsSomeoneIsInNotOnlySent() {
        let inbox = InboxSettings(defaults: UserDefaults(suiteName: "inbox-test-\(UUID())")!)
        var brief = Brief.sample
        brief.needsYou = []
        let slack = { (from: String, people: [String]) in
            CardSource(via: "slack", url: nil, place: "group DM", from: from, fromId: nil, channel: nil, people: people)
        }
        let first = brief.cards.first { $0.danger == nil }!
        var cards = (1...4).map { i in
            var c = first
            c.id = 100 + i
            return c
        }
        cards[0].source = slack("Ada", ["Bob"])
        cards[1].source = slack("Bob", [])
        cards[2].source = nil
        cards[2].reply = nil
        cards[2].title = "Deploy notes"
        cards[2].body = "Bob asked for the logs"
        cards[3].source = slack("Dan", [])
        brief.cards = cards
        inbox.toggle(involved: "Bob")
        let shown = inbox.arrange(brief, isNew: { _ in false }).flatMap(\.items).map(\.key)
        #expect(shown == cards.prefix(3).map { "c\($0.id)" }, "in the group DM, the sender, and named in the text; not Dan's")
        inbox.toggle(involved: "Dan")
        #expect(inbox.arrange(brief, isNew: { _ in false }).flatMap(\.items).count == 4, "several at once: any of them")
        #expect(InboxItem.card(cards[2]).people(known: ["Bo", "Bob"].map { PersonAlias(text: $0, name: $0, exact: false) }) == ["Bob"], "a whole name, not part of one")
    }

    @MainActor @Test func theInboxCountsWhatsNewOfWhatTheFiltersLetThrough() {
        let inbox = InboxSettings(defaults: UserDefaults(suiteName: "inbox-test-\(UUID())")!)
        let brief = Brief.sample
        let all = brief.needsYou.count + brief.cards.count
        let t = inbox.tally(brief, isNew: { $0 == "c3" })
        #expect(t.fresh == 1 && t.total == all)
        inbox.toggle(kind: .decision)
        #expect(inbox.tally(brief, isNew: { $0 == "c3" }) == (0, brief.needsYou.count))
        inbox.finding = true
        inbox.query = "zzz-nothing"
        #expect(inbox.tally(brief, isNew: { _ in true }).total == brief.needsYou.count, "not what's typed in Find")
    }

    @MainActor @Test func aFirstNameInTheTextIsThePersonAndAVerbIsNot() {
        let people = People()
        people.all = [
            Person(id: 1, name: "Mohamed Nadir RHAZI", slackHandle: "mohamed.rhazi890"),
            Person(id: 2, name: "Mark Twain", slackHandle: "mark"),
            Person(id: 3, name: "Ken Lee", slackHandle: "ken484"),
            Person(id: 4, name: "Ken Ito"),
        ]
        #expect(people.find("nadir")?.id == 1, "the name he goes by, only his")
        #expect(people.find("@ken484")?.id == 3)
        #expect(people.find("Ken") == nil, "two Kens: not a guess")
        let aliases = people.aliases(names: [])
        #expect(aliases.contains(PersonAlias(text: "Nadir", name: "Mohamed Nadir RHAZI", exact: true)))
        #expect(!aliases.contains { $0.text == "Ken" }, "a first name two people have")
        let first = Brief.sample.cards.first { $0.danger == nil }!
        var sync = first
        sync.source = nil
        sync.reply = nil
        sync.title = "Sync with Nadir and delete amplified-llm"
        sync.body = nil
        var mark = sync
        mark.title = "Mark PR ready for review"
        #expect(InboxItem.card(sync).people(known: aliases) == ["Mohamed Nadir RHAZI"])
        #expect(InboxItem.card(mark).people(known: aliases) == [], "Mark, the verb")
        #expect(People.initials("Nadir Akhmetov") == "NA")
    }

    @MainActor @Test func aProjectsLookIsKeptByNameAndDroppedWhenBackToItsOwn() {
        let looks = ProjectLooks()
        looks.all = looks.changed("pico", color: "blue")
        #expect(looks.all == [ProjectLook(project: "pico", color: "blue", icon: nil)])
        looks.all = looks.changed("PICO", icon: "code")
        #expect(looks.all == [ProjectLook(project: "PICO", color: "blue", icon: "code")], "the same project, any case")
        #expect(looks.hex("pico") == 0x4EA7FC)
        #expect(looks.symbol("pico") == "chevron.left.forwardslash.chevron.right")
        looks.all = looks.changed("pico", color: .some(nil), icon: .some(nil))
        #expect(looks.all.isEmpty)
        let old = try? JSONDecoder().decode(InboxFilters.self, from: Data(#"{"kind":["note"],"from":[],"project":[],"priority":[]}"#.utf8))
        #expect(old?.kind == [.note] && old?.involved == [], "filters kept before Involved still load")
    }

    @MainActor @Test func aCardOpenedOnAnotherDeviceIsNotNewHere() {
        let model = AppModel.preview()
        let key = "d13"
        #expect(model.isNew(key), "the sample has it new")
        model.brief?.opened = [key]
        #expect(!model.isNew(key), "opened on the Mac: not new here either")
        let decoded = try? Wire.decoder.decode(Brief.self, from: Data(#"{"needs_you":[],"in_progress":[],"done":[],"blocked":[]}"#.utf8))
        #expect(decoded?.opened == [], "an older Mac's brief has none")
        let down = try? Wire.decoder.decode(Brief.self, from: Data(#"{"needs_you":[],"in_progress":[],"done":[],"blocked":[],"sources_down":[{"source":"Slack","problem":"signed out"}]}"#.utf8))
        #expect(down?.sourcesDown == [SourceDown(source: "Slack", problem: "signed out")], "what the Mac says it can't reach")
    }

    @Test func historyFindsEveryWordInTitleProjectOrOutcome() {
        let items = [
            HistoryItem(key: "c30", title: "Watch CI and mark ready", project: "monorepo", outcome: "Went on its own", at: .now),
            HistoryItem(key: "d12", title: "Roll the fix out to all VPN users?", project: "vpn", outcome: "Chose “roll out”", at: .now),
        ]
        #expect(HistoryItem.matching("", in: items).count == 2)
        #expect(HistoryItem.matching("VPN roll", in: items).map(\.key) == ["d12"])
        #expect(HistoryItem.matching("monorepo went", in: items).map(\.key) == ["c30"])
        #expect(HistoryItem.matching("nothing", in: items).isEmpty)
    }

    @MainActor @Test func aRequestStaysWhileTheWorkItStartedIsAtIt() {
        let model = AppModel.preview()
        let now = Date()
        func task(_ status: TaskStatus) -> TaskLine {
            TaskLine(taskId: 70, title: "Fix CI", status: status, summary: nil, repo: "/r", lastActivityAt: now, proof: nil, blocker: nil, signalId: 42)
        }
        let answered = Request(text: "fix CI", state: .answered(LeadMessage(id: 1, text: "On it.", createdAt: now, signalId: 42)))
        model.brief?.inProgress = [task(.running)]
        #expect(model.going(for: answered), "answered, but its work runs: it stays")
        model.brief?.inProgress = [task(.awaitingDecision)]
        #expect(model.going(for: answered), "waiting on you: it stays")
        model.brief?.inProgress = []
        #expect(!model.going(for: answered), "its work ended: it settles")
    }

    @MainActor @Test func theNextCardIsTheOneAfterElseTheOneBefore() {
        let model = AppModel.preview()
        InboxSettings.shared.reset()
        let order = model.order()
        #expect(order.count >= 2)
        #expect(model.next(after: order[0]) == order[1])
        #expect(model.next(after: order[order.count - 1]) == order[order.count - 2])
        #expect(model.next(after: .card(9999)) == nil)
    }

    @MainActor @Test func byProjectMostUrgentFirstAndNoProjectLast() {
        let inbox = InboxSettings(defaults: UserDefaults(suiteName: "inbox-test-\(UUID())")!)
        inbox.display.groupBy = .project
        var brief = Brief.sample
        brief.cards.append(Card(id: 9, title: "loose", tone: .info, priority: .p0, createdAt: .now, updatedAt: .now))
        let groups = inbox.arrange(brief, isNew: { _ in false })
        #expect(groups.first?.title == "production")
        #expect(groups.dropLast().last?.title == "No project")
        #expect(groups.last?.title == "Quarantine")
        #expect(groups.first { $0.title == "storefront" }?.items.filter { $0.kind == .decision }.map(\.key) == ["d12"])
    }

    @Test func laterSaysWhatsScheduled() {
        #expect(LaterItem(key: "s3", title: "", at: nil, waitingFor: nil).isScheduled)
        #expect(!LaterItem(key: "c2", title: "", at: nil, waitingFor: nil).isScheduled)
    }
}

struct QuestionTests {
    @Test(arguments: ["why the second?", "What does it break", "explain the risk", "tell me more", "ok?"])
    func aQuestionAsks(text: String) {
        #expect(AppModel.isQuestion(text))
    }

    @Test(arguments: ["do the second one", "Retry it", "is fine, ship"])
    func anythingElseAnswers(text: String) {
        #expect(!AppModel.isQuestion(text))
    }
}

/// Each action, with made-up data: what it changes here, at once.
@MainActor
struct ActionTests {
    @Test func aReactionPutsTheCardAway() async {
        let model = AppModel.preview()
        let card = model.brief!.cards.first { $0.id == 5 }!
        await model.react(card)
        #expect(!model.brief!.cards.contains { $0.id == 5 })
    }

    @Test func aReplyYouSendWaitsWithUndoAndUndoneItsCardIsBack() async {
        let model = AppModel.preview()
        let card = model.brief!.cards.first { $0.id == 5 }!
        #expect(await model.send(card, text: "Yes, 4pm works."))
        #expect(!model.brief!.cards.contains { $0.id == 5 }, "on its way: out of the cards")
        let going = try! #require(model.brief!.sending.first { $0.id == 5 })
        #expect(going.reply?.edited == "Yes, 4pm works.")
        let due = try! #require(going.reply?.sendsAt)
        #expect(due > .now && due <= .now.addingTimeInterval(AppModel.sendDelay))
        #expect(Going.reply(going).what == "Sent to Sam in #releases")
        #expect(Going.reply(going).left(at: due.addingTimeInterval(-2.5)) == "3 s")
        #expect(Going.reply(going).left(at: due) == "…")
        #expect(GoingRow.takeBackLabel(.reply(going)) == "Undo: sent to Sam in #releases")
        #expect(model.going.map(\.id) == ["c5"], "on its way, to take back")

        #expect(await model.undoSend(going))
        #expect(model.brief!.sending.isEmpty)
        let back = try! #require(model.brief!.cards.first { $0.id == 5 })
        #expect(back.reply?.sendsAt == nil, "a draft again")
        #expect(back.reply?.edited == "Yes, 4pm works.", "with what you wrote")
    }

    @Test func openingTheNextCardIsOffUnlessYouTurnItOnAndOldDisplayOptionsKeep() throws {
        #expect(InboxDisplay().openNext == false, "off by default, as on the Mac")
        // Kept before it was added: what you chose stays, and it's off.
        let old = Data(#"{"groupBy":"project","order":"newest","unreadFirst":true,"unreadOnly":false,"showLater":false}"#.utf8)
        let d = try JSONDecoder().decode(InboxDisplay.self, from: old)
        #expect(d.groupBy == .project && d.order == .newest && d.unreadFirst && !d.showLater)
        #expect(d.openNext == false)
        var on = d
        on.openNext = true
        #expect(try JSONDecoder().decode(InboxDisplay.self, from: JSONEncoder().encode(on)).openNext)
    }

    @Test func aLineSitsWhereTheCardWasTheNextCardRightBelow() async throws {
        let model = AppModel.preview()
        let before = model.groups().flatMap(\.items).map(\.key)
        let decision = try #require(model.brief!.needsYou.first)
        let key = "d\(decision.decisionId)"
        let i = try #require(before.firstIndex(of: key))
        #expect(await model.answer(decision, with: decision.options[0]))
        let shown = model.groups().flatMap(\.items).map(\.key)
        let at = model.goingAt(shown: shown)
        let next = i + 1 < before.count ? before[i + 1] : AppModel.end
        #expect(at[next]?.map(\.id) == [key], "before the card that came after it")
        // Where it was isn't shown (filtered out): over the list.
        #expect(model.goingAt(shown: []).keys.sorted() == [AppModel.top])
    }

    @Test func whatYouTellPicoWaitsAndUnsayingPutsItBack() async {
        let model = AppModel.preview()
        model.settings?.hold = Hold(secs: 5, kinds: [.prompt])
        let before = model.requests.count
        await model.sayHeld("Ship the release")
        #expect(model.saying?.text == "Ship the release")
        #expect(model.requests.count == before, "not sent yet")
        #expect(model.unsay() == "Ship the release")
        #expect(model.saying == nil)
        await model.sayHeld("Ship it")
        await model.sayHeldNow()
        #expect(model.saying == nil)
        #expect(model.requests.contains { $0.text == "Ship it" })
    }

    @Test func anAnswerWaitsOnTopToTakeBackAndTakenBackItsDecisionIsBack() async throws {
        let model = AppModel.preview()
        let decision = try #require(model.brief!.needsYou.first)
        let option = decision.options[0]
        #expect(await model.answer(decision, with: option))
        #expect(!model.brief!.needsYou.contains { $0.decisionId == decision.decisionId }, "out of the decisions")
        let held = try #require(model.brief!.held.first)
        let due = try #require(held.held?.at)
        #expect(due > .now && due <= .now.addingTimeInterval(5))
        #expect(Going.answer(held).what == "Chose “\(option)”")
        #expect(Going.answer(held).left(at: due.addingTimeInterval(-2.5)) == "3 s")
        #expect(GoingRow.takeBackLabel(.answer(held)) == "Undo: chose “\(option)”")

        #expect(await model.takeBack(held))
        #expect(model.brief!.held.isEmpty)
        #expect(model.brief!.needsYou.first?.decisionId == decision.decisionId, "back, on top")
        #expect(model.brief!.needsYou.first?.held == nil)

        // Settings: what isn't held counts at once.
        await model.setHold(Hold(secs: 5, kinds: [.slackReply]))
        #expect(model.holdFor(HoldKind.of(decision.kind)) == nil)
        #expect(await model.answer(decision, with: option))
        #expect(model.brief!.held.isEmpty)
        // Under Agents: what waited for usage waits for you when it's back.
        await model.setAutoResume(false)
        #expect(model.settings?.autoResume == false)
        // Usage kept back for critical work, and agents kept to projects.
        await model.setReserve(Reserve(percent: 30, priority: .p1, projects: ["ops"], contexts: []))
        #expect(model.settings?.reserve?.percent == 30)
        await model.setAgentProjects("claude", ["pico"])
        #expect(model.settings?.agentProjects?.contains(AgentProjects(agent: "claude", projects: ["pico"])) == true)
        await model.setAgentProjects("claude", [])
        #expect(model.settings?.agentProjects?.contains { $0.agent == "claude" } == false, "none: any project")
        // What the lead and its workers run on.
        await model.setModels(lead: true, ModelChoice(harness: "api", model: "claude-opus-5-5", effort: .max))
        await model.setModels(lead: false, ModelChoice(harness: "codex", effort: .low))
        #expect(model.settings?.models?.lead == ModelChoice(harness: "api", model: "claude-opus-5-5", effort: .max))
        #expect(model.settings?.models?.workers.effort == .low)
    }

    @Test func holdSettingsDecodeAsTheMacSaysThem() throws {
        let s = try Wire.decoder.decode(PicoSettings.self, from: Data(#"""
        {"developer":false,"access":"ask","time_zone":"","hold":{"secs":10,"kinds":["slack_reply","lead_question"]}}
        """#.utf8))
        #expect(s.hold == Hold(secs: 10, kinds: [.slackReply, .leadQuestion]))
        #expect(s.autoResume == nil, "an older Mac: it always resumes")
        let a = try Wire.decoder.decode(PicoSettings.self, from: Data(#"{"developer":false,"access":"ask","auto_resume":false}"#.utf8))
        #expect(a.autoResume == false)
        let r = try Wire.decoder.decode(PicoSettings.self, from: Data(#"""
        {"developer":false,"access":"ask","reserve":{"percent":20,"priority":"P1","projects":["pico"],"contexts":["work"]},
         "agent_projects":[{"agent":"codex","projects":["monorepo"]}]}
        """#.utf8))
        #expect(r.reserve == Reserve(percent: 20, priority: .p1, projects: ["pico"], contexts: ["work"]))
        #expect(r.agentProjects == [AgentProjects(agent: "codex", projects: ["monorepo"])])
        #expect(a.reserve == nil, "an older Mac: none kept back")
        let m = try Wire.decoder.decode(PicoSettings.self, from: Data(#"""
        {"developer":false,"access":"ask","models":{"lead":{"harness":"api","effort":"xhigh"},"workers":{}}}
        """#.utf8))
        #expect(m.models == Models(lead: ModelChoice(harness: "api", effort: .xhigh)))
        #expect(a.models == nil, "an older Mac: its config")
        let u = try Wire.decoder.decode(PicoSettings.self, from: Data(#"""
        {"developer":false,"access":"ask","models_in_use":{"lead":{"harness":"claude-code","model":"opus"},"workers":{"harness":"claude"}}}
        """#.utf8))
        #expect(u.modelsInUse?.lead == ModelChoice(harness: "claude-code", model: "opus"))
        let d = try Wire.decoder.decode(Brief.self, from: Data(#"""
        {"held":[{"decision_id":3,"kind":{"type":"permission"},"priority":"P1","question":"Run it?","options":["allow","deny"],
                  "created_at":"2026-12-08T09:00:00Z","held":{"answer":"allow","at":"2026-12-08T09:00:05Z"}}]}
        """#.utf8))
        #expect(d.held.first?.held?.answer == "allow")
        #expect(HoldKind.of(d.held[0].kind) == .permission)
    }

    @Test func projectSetupsAndWorktreesAsTheMacHasThem() async throws {
        let s = try Wire.decoder.decode(PicoSettings.self, from: Data(#"""
        {"developer":false,"access":"ask","project_setups":[{"project":"pico","worktrees":false,"copy":[".env"],"script":"bun install"}]}
        """#.utf8))
        #expect(s.projectSetups == [ProjectSetup(project: "pico", worktrees: false, copy: [".env"], script: "bun install")])
        let old = try Wire.decoder.decode(PicoSettings.self, from: Data(#"{"developer":false,"access":"ask"}"#.utf8))
        #expect(old.projectSetups == nil, "an older Mac: no worktrees")
        // Left out of a change, it stays: only sent when there's one.
        let sent = String(decoding: try Wire.encoder.encode(s), as: UTF8.self)
        #expect(sent.contains(#""project_setups":[{"#))
        let list = try Wire.decoder.decode([WorktreeInfo].self, from: Data(#"""
        [{"task_id":84,"title":"Fix the login","status":"awaiting_decision","project":"storefront",
          "worktree":{"repo":"/r","path":"/w","dir":"/w","branch":"pico/t84-fix","base":"main"},"exists":true,"uncommitted":1,"ahead":2}]
        """#.utf8))
        #expect(list.first?.taskId == 84)
        #expect(list.first?.status == .awaitingDecision)
        #expect(ProjectsView.progress(list[0]) == "pico/t84-fix · 2 commits ahead of main · 1 file not committed")

        // Setups: saved, replaced by project (whatever its case), removed.
        let model = AppModel.preview()
        #expect(await model.setProjectSetup(ProjectSetup(project: "pico", copy: [".env"], script: "bun install")))
        #expect(await model.setProjectSetup(ProjectSetup(project: "Pico", worktrees: false)))
        #expect(model.settings?.projectSetups?.filter { $0.project.lowercased() == "pico" } == [ProjectSetup(project: "Pico", worktrees: false)])
        await model.removeProjectSetup("storefront")
        #expect(model.settings?.projectSetups?.contains { $0.project == "storefront" } == false)

        // On disk: what each has come to; Remove, and with work not committed, what it loses.
        await model.loadWorktrees()
        let worktrees = try #require(model.worktrees)
        let kept = try #require(worktrees.first { $0.uncommitted > 0 })
        #expect(ProjectsView.progress(kept) == "pico/t84-fix-the-login · 3 commits ahead of main · 2 files not committed")
        #expect(ProjectsView.removeLabel(kept, confirming: false) == "Remove")
        #expect(ProjectsView.removeLabel(kept, confirming: true) == "Remove, losing 2 files")
        let gone = try #require(worktrees.first { !$0.exists })
        #expect(ProjectsView.progress(gone) == "pico/t77-release-notes · made again when its work continues")
        #expect(worktrees.contains { $0.status.isOpen }, "one whose work is going: not removable")
        #expect(await model.removeWorktree(kept, force: true))
        #expect(model.worktrees?.contains { $0.taskId == kept.taskId } == false)
    }

    @Test func howFinishedWorkLandsGoesBothWays() throws {
        let s = try Wire.decoder.decode(PicoSettings.self, from: Data(#"""
        {"developer":false,"access":"ask","project_setups":[{"project":"pico","worktrees":true,"copy":[],"script":"","landing":"merge_push"},
                                                         {"project":"old","worktrees":true,"copy":[],"script":""},
                                                         {"project":"newer","landing":"squash"}]}
        """#.utf8))
        #expect(s.projectSetups?.map(\.landing) == [.mergePush, .auto, .auto], "missing or unknown: Automatic")
        let sent = String(decoding: try Wire.encoder.encode(s.projectSetups![0]), as: UTF8.self)
        #expect(sent.contains(#""landing":"merge_push""#))
        let back = try Wire.decoder.decode(ProjectSetup.self, from: Data(sent.utf8))
        #expect(back == s.projectSetups![0])
        #expect(String(localized: Landing.pr.label) == "Pull request")
        #expect(String(localized: Landing.auto.detail) == "A pull request on GitHub, else Merge")
    }

    @Test func aStepPicoRunsItselfIsStartedNotOpened() throws {
        let steps = try Wire.decoder.decode([NextStep].self, from: Data(#"""
        [{"label":"Merge into main","run":"merge"},
         {"label":"Delete 3 branches","run":"delete_branches","url":"https://github.com/o/r/branches"},
         {"label":"Open the PR","url":"https://github.com/o/r/pull/9"}]
        """#.utf8))
        #expect(steps[0].run == "merge")
        #expect(!steps[0].isLink && !steps[1].isLink, "started with POST /v1/cards/{id}/act")
        #expect(steps[2].isLink)
    }

    @Test func quarantineInAndOut() async {
        let model = AppModel.preview()
        let card = model.brief!.cards.first { $0.id == 3 }!
        await model.markDanger(card, why: "  asks for money  ")
        #expect(model.brief!.cards.first { $0.id == 3 }?.danger == "asks for money")
        await model.markSafe(model.brief!.cards.first { $0.id == 3 }!)
        #expect(model.brief!.cards.first { $0.id == 3 }?.danger == nil)

        let attack = model.brief!.cards.first { $0.id == 6 }!
        model.adversaries = []
        await model.treatAsAdversarial(attack)
        #expect(model.adversaries?.map(\.id) == ["U0BAD"])
        await model.stopTreating(model.adversaries![0])
        #expect(model.adversaries?.isEmpty == true)
    }

    @Test func aReplyToACardSaysWhichAndPutsItAway() async {
        let model = AppModel.preview()
        let card = model.brief!.cards.first { $0.id == 4 }!
        #expect(await model.reply(to: card, "  ship it  "))
        let request = model.requests.first
        #expect(request?.text == "ship it")
        #expect(request?.sent == "Re c4 \"Bumped serde to 1.0.229\": ship it")
        #expect(request?.about == "Bumped serde to 1.0.229", "over the prompt, it says what it replies to")
        #expect(!model.brief!.cards.contains { $0.id == 4 })
    }

    @Test func aDecisionAnsweredInYourWordsOrAskedAbout() async {
        let model = AppModel.preview()
        let decision = model.brief!.needsYou[0]
        #expect(await model.respond(to: decision, "why not skip?") == .asked)
        #expect(model.brief!.needsYou.contains { $0.decisionId == decision.decisionId }, "asking leaves it up")
        #expect(await model.respond(to: decision, "retry once, then skip") == .answered)
        #expect(!model.brief!.needsYou.contains { $0.decisionId == decision.decisionId })
    }

    @Test func projectsMoveRenameAndJoinASpace() async {
        let model = AppModel.preview()
        #expect(model.projects == ["ops", "pico", "production", "storefront"])
        let card = model.brief!.cards.first { $0.id == 4 }!
        await model.move(card, to: "storefront")
        #expect(model.brief!.cards.first { $0.id == 4 }?.project == "storefront")
        await model.renameProject("storefront", to: "shop")
        #expect(model.brief!.cards.filter { $0.project == "shop" }.count == 2)
        #expect(model.brief!.needsYou.first?.project == "shop")
        await model.setSpace("shop", "Example")
        #expect(model.brief!.cards.first { $0.id == 4 }?.space == "Example")
        #expect(model.spaces == ["Example"])
    }

    @Test func theShieldAndDeveloperMode() async {
        let model = AppModel.preview()
        await model.setAccess(.full)
        #expect(model.settings?.access == .full)
        #expect(!model.developer)
        await model.setDeveloper(true)
        #expect(model.developer)
    }

    @Test func filesGoWithTheNextMessage() async throws {
        let model = AppModel.preview()
        model.attach(Data("hello".utf8), name: "note.txt", type: "text/plain")
        #expect(model.attaching)
        for _ in 0..<50 where model.attaching { try await Task.sleep(for: .milliseconds(20)) }
        #expect(model.attachments.first?.uploaded?.name == "note.txt")
        await model.say("read this")
        #expect(model.requests.last?.files == ["note.txt"])
        #expect(model.attachments.isEmpty, "they went with it")
    }

    @Test func aLongPasteGoesAsATextFile() async throws {
        let log = (1...84).map { "line \($0): something happened" }.joined(separator: "\n")
        let before = "why does this fail? "
        let split = try #require(LongPaste.split(old: before, new: before + log))
        #expect(split.kept == before && split.pasted == log)
        #expect(LongPaste.split(old: before, new: before + "just this") == nil, "a short paste is just text")
        #expect(LongPaste.split(old: "ab", new: "a" + log + "b")?.kept == "ab", "anywhere in the prompt")
        #expect(LongPaste.split(old: before, new: log) == nil, "not when it replaced what was there")

        let model = AppModel.preview()
        model.attachPasted(log)
        #expect(model.attachments.first?.title == "Pasted text, 84 lines")
        #expect(model.attachments.first?.name.hasPrefix("pasted-") == true && model.attachments.first?.type == "text/plain")
    }

    @Test func whatYouOpenedIsntNew() {
        let model = AppModel.preview()
        #expect(model.isNew("c6") && !model.isNew("c5"))
        model.markOpened("c6")
        #expect(!model.isNew("c6"))
    }

    @Test func historyInFull() async throws {
        let model = AppModel.preview()
        let detail = try await model.historyDetail("c1")
        #expect(detail.card?.title == "Bumped tokio to 1.54")
        #expect(!detail.steps.isEmpty)
    }

    /// Threads, as the Mac's: the list, any item's key finds its thread, and a card's page shows
    /// what came before it (a decision, then this card).
    @Test func threadsAndWhatCameBeforeACard() async throws {
        let model = AppModel.preview()
        await model.loadThreads()
        #expect(model.threads?.count == PicoThread.samples.count)
        let fromCard = try #require(try await model.thread("c5"))
        let fromMessage = try #require(try await model.thread("s2"))
        #expect(fromCard.summary.key == "s1" && fromMessage.summary.key == "s1", "any of its items finds it")
        #expect(try await model.thread("t32")?.summary.key == "m1", "a task finds its thread too")
        #expect(try await model.thread("c99") == nil, "in none: nothing to show")
        let earlier = fromCard.earlier(than: "c5")
        guard case .card("d9", _, _, let outcome) = earlier.first(where: { $0.key?.hasPrefix("d") == true }) else {
            Issue.record("the decision before the card")
            return
        }
        #expect(outcome == "Chose “squash”")
        #expect(earlier.last?.key == "s2", "most recent last")
        #expect(fromCard.summary.open == ["c5"] && fromCard.summary.with == "Sam")
    }
}

struct AppearanceTests {
    @Test func eachStyleAndColourHasItsIcon() throws {
        // Every style in every colour it takes (as the Mac's `icons.test.ts`): 89, each with a set.
        let names = IconStyle.allCases.flatMap { style in style.colours.isEmpty ? [style.name(nil)] : style.colours.map { style.name($0) } }
        #expect(names.count == 76)
        let bundle = Bundle(for: AppModel.self)
        for name in names {
            #expect(UIImage(named: "Icons/\(name)", in: bundle, with: nil) != nil, "\(name) has a preview")
        }
        #expect(IconStyle.soft3d.name(.teal) == "soft-3d-teal")
        #expect(IconStyle.metal.name(nil) == "metal")
    }

    @Test func pico_s_ownIconIsSoft3DAndADebugBuild_sIsTheBlueprint() {
        #expect(IconChoice.alternate("soft-3d-teal", debug: false) == nil, "Pico's own")
        #expect(IconChoice.alternate("blueprint-3d", debug: false) == "AppIcon-blueprint-3d")
        #expect(IconChoice.alternate("blueprint-3d", debug: true) == nil, "a Debug build's own")
        #expect(IconChoice.alternate("soft-3d-teal", debug: true) == "AppIcon")
        #expect(IconChoice.alternate("neon-pink", debug: true) == "AppIcon-neon-pink")
        #expect(IconChoice.own.style == .blueprint3d, "the tests run a Debug build")
    }

    @Test func aColourAStyleCantTakeFallsBackToTheAccent() {
        #expect(IconStyle.neon.colour(nil, accent: .pink) == .pink)
        #expect(IconStyle.neon.colour(.aurora, accent: .pink) == .pink)
        #expect(IconStyle.white3d.colour(.aurora, accent: .pink) == .aurora)
        #expect(IconStyle.soft3d.colour(.white, accent: .lime) == .white)
        #expect(IconStyle.metal.colour(.pink, accent: .teal) == nil)
    }

    @MainActor
    @Test func choicesAreKept() throws {
        let defaults = try #require(UserDefaults(suiteName: "pico.tests.appearance"))
        defaults.removePersistentDomain(forName: "pico.tests.appearance")
        let look = Appearance(defaults: defaults)
        #expect(look.theme == .system && look.accent == .own && look.icon == .own && look.island)
        #expect(Accent.own == .blue, "a Debug build's own, as a developer build's on the Mac")
        look.theme = .dark
        look.accent = .violet
        look.icon = IconChoice(style: .white3d, colour: .sunset)
        look.island = false
        let again = Appearance(defaults: defaults)
        #expect(again.theme == .dark && again.accent == .violet && again.icon == IconChoice(style: .white3d, colour: .sunset) && !again.island)
        #expect(again.iconName == "white-3d-sunset")
        #expect(again.usageShows == .used, "how much is used, by default")
        again.usageShows = .left
        #expect(Appearance(defaults: defaults).usageShows == .left)
        again.icon = IconChoice(style: .neon, colour: nil)
        #expect(Appearance(defaults: defaults).iconName == "neon-violet", "the accent, followed")
        // Picking the build's own keeps no choice: it stays the build's own.
        again.accent = .own
        #expect(defaults.string(forKey: "appearance.accent") == nil)
        // The layout: the tabs until you choose Now and Threads, kept per device.
        #expect(again.layout == .tabs)
        #expect(HomeLayout.tabs.tabs == [.cards, .tasks, .history, .chat])
        again.layout = .threads
        #expect(Appearance(defaults: defaults).layout == .threads)
        #expect(HomeLayout.threads.tabs == [.cards, .threads])
    }
}

struct PicoMascotTests {
    @Test func picoIsARingWithAFaceBrokenOpenWhenBlocked() {
        func ring(_ pose: PicoPose) -> Int {
            PicoSprite.cells(pose, colour: 0x00F0C8).filter { let d = hypot(Double($0.x) - 11.5, Double($0.y) - 11.5); return d > 8.4 && d <= 10.7 }.count
        }
        #expect(ring(.blocked) < ring(.idle))
        for pose in PicoPose.allCases { #expect(PicoSprite.cells(pose, colour: 0xFF5CC8).count > 200) }
        #expect(PicoSprite.mix(0x00F0C8, 0x000000, 0.25) == 0x00B496)
    }

    @Test func theIslandGoesByTheBriefTheMostPressingFirst() throws {
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        func task(_ status: TaskStatus, _ ago: TimeInterval = 0) -> TaskLine {
            TaskLine(taskId: 1, title: "t", status: status, summary: nil, repo: "/r", lastActivityAt: now.addingTimeInterval(-ago), proof: nil, blocker: nil, signalId: nil)
        }
        var brief = Brief()
        #expect(IslandState.from(brief, connected: true, now: now) == nil, "nothing to show")
        brief.done = [task(.done, 60)]
        #expect(IslandState.from(brief, connected: true, now: now)?.pose == .done)
        #expect(IslandState.from(brief, connected: true, now: now.addingTimeInterval(IslandState.doneFor)) == nil)
        brief.pending = [7]
        #expect(IslandState.from(brief, connected: true, now: now)?.label == "thinking")
        brief.inProgress = [task(.running), task(.running), task(.idle)]
        #expect(IslandState.from(brief, connected: true, now: now) == IslandState(pose: .working, label: "running", count: 2))
        brief.blocked = [task(.blocked)]
        #expect(IslandState.from(brief, connected: true, now: now)?.pose == .blocked)
        brief.cards = [Card(id: 9, title: "Bumped serde", tone: .done, priority: .p2, createdAt: now, updatedAt: now)]
        #expect(IslandState.from(brief, connected: true, now: now)?.pose == .blocked, "work finished doesn't need you")
        brief.cards.append(Card(id: 10, title: "Staging is slow", tone: .info, priority: .p2, createdAt: now, updatedAt: now))
        #expect(IslandState.from(brief, connected: true, now: now) == IslandState(pose: .needs, label: "needs you", count: 1, ahead: "card"))
        brief.opened = ["c10"]
        #expect(IslandState.from(brief, connected: true, now: now)?.ahead == nil, "seen: still counted, not lit")
        brief.opened = []
        brief.needsYou = Brief.sample.needsYou
        #expect(IslandState.from(brief, connected: true, now: now)?.pose == .needs)
        #expect(IslandState.from(brief, connected: false, now: now) == nil, "not while the Mac is away")
        #expect(IslandState.offline.pose == .asleep, "asleep instead, as the Mac's menu bar")
        let asleep = PicoActivityAttributes.ContentState(pose: .asleep, label: IslandState.offline.label, count: 0, spin: 0, colour: 0x5EEAD4)
        #expect(asleep.shortCount == "zz")
        #expect(asleep.line == "Mac disconnected")
        // Without a word from the Mac for a while (Pico quit there, or it slept): stale, and the
        // lock screen and island say so, whatever the Mac last sent.
        let needs = PicoActivityAttributes.ContentState(pose: .needs, label: "need you", count: 3, spin: 0, colour: 0x5EEAD4, ahead: "urgent")
        #expect(needs.shown(stale: false) == needs)
        let gone = needs.shown(stale: true)
        #expect((gone.pose, gone.line, gone.shortCount, gone.ahead) == (.asleep, "Mac disconnected", "zz", nil))
        #expect(IslandState.aliveFor == 15 * 60, "as the Mac's ALIVE_FOR")
        let fromTheMac = #"{"pose":"asleep","label":"Mac disconnected","count":0,"spin":0.0,"colour":3134655}"#
        let said = try? JSONDecoder().decode(PicoActivityAttributes.ContentState.self, from: Data(fromTheMac.utf8))
        #expect(said?.line == "Mac disconnected", "what the Mac sends as it stops decodes")
    }

    /// What the Mac pushes to move the island (`crates/daemon/src/island.rs`, its test
    /// `the_push_is_what_the_phones_activity_decodes`) is what the activity decodes, with Apple's
    /// default decoding; and what the phone registers is what the Mac reads.
    @Test func theMacsIslandPushDecodesAndTheRegistrationIsTheMacs() throws {
        let fromTheMac = #"{"pose":"needs","label":"need you","count":2,"spin":0.0,"colour":3134655,"ahead":"decision"}"#
        let state = try JSONDecoder().decode(PicoActivityAttributes.ContentState.self, from: Data(fromTheMac.utf8))
        #expect(state == PicoActivityAttributes.ContentState(pose: .needs, label: "need you", count: 2, spin: 0, colour: 0x2FD4BF, ahead: "decision"))
        #expect(state.countColour == 0xFF3DF0, "a decision's pink, as the Mac's island")
        let older = #"{"pose":"needs","label":"need you","count":2,"spin":0.0,"colour":3134655}"#
        #expect(try JSONDecoder().decode(PicoActivityAttributes.ContentState.self, from: Data(older.utf8)).ahead == nil, "a Mac without it still decodes")
        #expect(state.line == "2 need you")
        let on = IslandRegistration(start: "ab", activity: nil, env: "production", colour: 0x2FD4BF, topic: "com.picolayer.Pico.dev")
        let json = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(on)) as? [String: Any])
        #expect(Set(json.keys) == ["start", "env", "colour", "topic"])
        #expect(json["topic"] as? String == "com.picolayer.Pico.dev")
        #expect(json["colour"] as? Int == 0x2FD4BF)
        #expect(Data([0x0A, 0xFF]).hex == "0aff")
    }
}

@MainActor
struct CacheTests {
    @Test func theLastBriefIsKept() throws {
        let url = URL.temporaryDirectory.appending(path: "pico-tests/brief-\(UUID()).json")
        #expect(BriefCache.load(from: url) == nil)
        BriefCache.save(.sample, to: url)
        let kept = try #require(BriefCache.load(from: url))
        #expect(kept.cards.map(\.id) == Brief.sample.cards.map(\.id))
        #expect(kept.needsYou.first { $0.decisionId == 13 }?.kind.call == "$ aws logs tail /ecs/cart --since 2h")
        BriefCache.clear(at: url)
        #expect(BriefCache.load(from: url) == nil)
    }

    @Test func spendReadsAsTheMacSaysIt() {
        #expect(UsageView.spent(Spent(steps: 0, tokens: 0, cachedTokens: 0, costUsd: 0)) == "nothing")
        #expect(UsageView.count(3_400_000) == "3.4M" && UsageView.count(1234) == "1.2k" && UsageView.count(12) == "12")
        #expect(AddMenu.name("photo", "jpg", at: Date(timeIntervalSince1970: 0)).hasPrefix("photo-19"))
    }
}

/// Pico's camera and shortcuts: what the camera keeps and how it's named, and what Siri says
/// when asked what needs you.
struct CameraAndShortcutsTests {
    @Test func whatTheCameraTookIsKeptNamedAndDescribed() throws {
        let folder = FileManager.default.temporaryDirectory.appending(path: "captures-test-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: folder) }
        let at = Date(timeIntervalSince1970: 1_800_000_000)
        let photo = try Captured.photo(Data([0xFF, 0xD8, 0xFF])).keep(in: folder, at: at)
        #expect(photo.lastPathComponent == "photo-\(Captured.stamp(at)).jpg")
        let movie = FileManager.default.temporaryDirectory.appending(path: "picked-\(UUID().uuidString).MOV")
        try Data([0, 0, 0]).write(to: movie)
        defer { try? FileManager.default.removeItem(at: movie) }
        let video = try Captured.video(movie).keep(in: folder, at: at.addingTimeInterval(1))
        #expect(video.pathExtension == "mov")
        try Data().write(to: folder.appending(path: "notes.txt"))
        #expect(Captured.files(in: folder) == [photo, video], "photos and videos, oldest first")
        #expect(Captured.type(of: photo) == "image/jpeg")
        #expect(Captured.type(of: video) == "video/quicktime")
    }

    @Test func whatNeedsYouInASentence() {
        var brief = Brief()
        #expect(AppModel.summary(of: brief) == "Nothing needs you.")
        brief.needsYou = Array(Brief.sample.needsYou.prefix(1))
        let first = brief.needsYou[0].question
        #expect(AppModel.summary(of: brief) == "1 thing needs you: \(first).")
        brief.cards = Array(repeating: Brief.sample.cards[0], count: 3)
        let all = AppModel.summary(of: brief)
        #expect(all.hasPrefix("4 things need you: \(first);"))
        #expect(all.contains(", and 1 more."))
    }
}
