// The phone's side of the wire: link codes, the live stream, and the daemon's JSON.

import Foundation
import Testing
import UserNotifications
@testable import pico

struct LinkCodeTests {
    @Test func aCodeFromTheMacSaysWhereToGo() throws {
        let code = try #require(LinkCode("pico://link?v=1&host=100.101.1.2&host=mac.example.ts.net&port=7517&code=abc123&mac=Oleks%27s%20Mac"))
        #expect(code.hosts == ["100.101.1.2", "mac.example.ts.net"])
        #expect(code.port == 7517)
        #expect(code.code == "abc123")
        #expect(code.mac == "Oleks's Mac")
    }

    @Test(arguments: [
        "https://example.com/link?host=1.2.3.4&port=1&code=x",
        "pico://link?port=7517&code=x",
        "pico://link?host=1.2.3.4&code=x",
        "pico://link?host=1.2.3.4&port=99999&code=x",
        "pico://link?host=1.2.3.4&port=7517",
        "pico://other?host=1.2.3.4&port=7517&code=x",
        "not a link",
    ])
    func anythingElseIsNotACode(text: String) {
        #expect(LinkCode(text) == nil)
    }

    @Test func theHostThatAnsweredLastIsTriedFirst() {
        var link = MacLink(hosts: ["100.101.1.2", "mac.example.ts.net", "::1"], port: 7517, mac: "Mac", deviceId: "p1", token: "t")
        #expect(link.bases.map(\.absoluteString) == ["http://100.101.1.2:7517", "http://mac.example.ts.net:7517", "http://[::1]:7517"])
        link.lastHost = "mac.example.ts.net"
        #expect(link.bases.first?.absoluteString == "http://mac.example.ts.net:7517")
    }
}

struct UrgentAlertTests {
    @Test func urgentOnesRingUnlessTurnedOff() {
        var prefs = RingPrefs()
        #expect(prefs.priorities == ["P0"], "production or customers hurting, out of the box")
        prefs.upTo = "P1"
        #expect(prefs.priorities == ["P0", "P1"])
        prefs.on = false
        #expect(prefs.priorities.isEmpty)
    }

    @Test func whatRingsIsKeptOnThePhone() throws {
        let defaults = try #require(UserDefaults(suiteName: "pico.tests.\(UUID().uuidString)"))
        #expect(RingPrefs.load(defaults) == RingPrefs())
        RingPrefs(on: true, upTo: "P1").save(defaults)
        #expect(RingPrefs.load(defaults).priorities == ["P0", "P1"])
    }

    @Test func theMacIsToldWhatRingsInItsOwnWords() throws {
        let said = PushRegistration(
            token: "ab12", env: "sandbox", alerts: .init(ring: ["P0"], critical: false, alarms: true))
        let json = try #require(try JSONSerialization.jsonObject(with: JSONEncoder().encode(said)) as? [String: Any])
        #expect(json["token"] as? String == "ab12")
        #expect(json["env"] as? String == "sandbox")
        let alerts = try #require(json["alerts"] as? [String: Any])
        #expect(alerts["ring"] as? [String] == ["P0"])
        #expect(alerts["critical"] as? Bool == false)
        #expect(alerts["alarms"] as? Bool == true)
    }

    @Test func onlyWhatTheMacMarkedRings() {
        #expect(Ring.wanted(["ring": true, "about": "c7"]))
        #expect(!Ring.wanted(["about": "c7"]))
        #expect(!Ring.wanted(["ring": "yes"]))
    }

    @Test func oneAlarmPerCardOrDecision() {
        #expect(Ring.id(for: "c7") == Ring.id(for: "c7"), "the extension and the app ring the same one")
        #expect(Ring.id(for: "c7") != Ring.id(for: "d7"))
        let id = Ring.id(for: "c7").uuidString
        #expect(id[id.index(id.startIndex, offsetBy: 14)] == "5", "a name-based UUID")
    }

    @Test func imOnItIsAButton() {
        #expect(NoteAction(rawValue: "ack") == .ack)
        #expect(AcknowledgeIntent(about: "c7").about == "c7")
    }
}

struct StreamTests {
    private func events(_ text: String) -> [String] {
        var parser = SSEParser()
        return text.utf8.compactMap { parser.feed($0) }.map { "\($0.event)=\($0.data)" }
    }

    @Test func eventsEndAtABlankLine() {
        let got = events("event: brief\ndata: {\"a\":1}\n\n:keep-alive\n\nevent: message\r\ndata: one\r\ndata: two\r\n\r\ndata: bare\n\n")
        #expect(got == ["brief={\"a\":1}", "message=one\ntwo", "message=bare"])
    }

    @Test func anEventWithoutItsBlankLineIsNotSentYet() {
        #expect(events("event: brief\ndata: {}\n").isEmpty)
    }
}

struct WireTests {
    @Test(arguments: [
        ("2026-12-04T03:17:18Z", 0.0),
        ("2026-12-04T03:17:18.5Z", 0.5),
        ("2026-12-04T03:17:18.123456789Z", 0.123456789),
        ("2026-12-04T04:17:18.25+01:00", 0.25),
    ])
    func timesParseWithAnyFraction(text: String, fraction: Double) throws {
        let date = try #require(Wire.parseDate(text))
        let whole = try #require(Wire.parseDate("2026-12-04T03:17:18Z"))
        #expect(abs(date.timeIntervalSince(whole) - fraction) < 0.000_001)
    }

    @Test func aBriefFromTheMacDecodes() throws {
        let brief = try Wire.decoder.decode(Brief.self, from: Data(Fixtures.brief.utf8))
        #expect(brief.needsYou.first?.question == "Retry the flaky test, or skip it?")
        #expect(brief.needsYou.first?.choices.last?.oneWay == true)
        #expect(brief.needsYou.first?.kind.type == "worker_question")
        let card = try #require(brief.cards.first)
        #expect(card.source?.from == "Sam")
        #expect(card.reply?.draft == "Yes, Friday works.")
        if case .facts(let facts) = card.visual {
            #expect(facts.first?.tone == .ok)
        } else {
            Issue.record("expected facts")
        }
        #expect(brief.inProgress.first?.status == .awaitingDecision)
        #expect(brief.later.first?.waitingFor == "a Slack message from Sam")
    }

    @Test func listsAndFlagsTheMacLeavesOutAreEmpty() throws {
        let json = #"{"id":1,"title":"t","body":null,"tone":"info","task_id":null,"priority":"P2","by":"lead","created_at":"2026-12-04T03:17:18Z","updated_at":"2026-12-04T03:17:18Z"}"#
        let card = try Wire.decoder.decode(Card.self, from: Data(json.utf8))
        #expect(card.links.isEmpty && card.checks.isEmpty && card.actions.isEmpty)
    }

    @Test func messagesAndActivityDecode() throws {
        let message = try Wire.decoder.decode(LeadMessage.self, from: Data(#"{"id":3,"text":"On it.","created_at":"2026-12-04T03:17:18.1Z","signal_id":9,"reply_to":"Fix it","visual":{"type":"tree","rows":[{"depth":0,"label":"code"}]}}"#.utf8))
        #expect(message.replyTo == "Fix it")
        #expect(message.visual == .tree([TreeRow(depth: 0, label: "code")]))
        let idle = try Wire.decoder.decode(LeadActivity?.self, from: Data("null".utf8))
        #expect(idle == nil)
        let busy = try Wire.decoder.decode(LeadActivity?.self, from: Data(#"{"signal_id":9,"kind":"handing_off","detail":null,"since":"2026-12-04T03:17:18Z"}"#.utf8))
        #expect(busy?.kind == .handingOff)
    }

    @Test func laterIsAnHourThreeTomorrowAndMonday() throws {
        var calendar = Calendar(identifier: .gregorian)
        calendar.timeZone = try #require(TimeZone(identifier: "UTC"))
        // A Monday, at 14:00.
        let now = try #require(Wire.parseDate("2026-11-30T14:00:00Z"))
        let times = LaterTime.choices(from: now, calendar: calendar).map(\.at)
        #expect(times[0] == now.addingTimeInterval(3600))
        #expect(times[2] == Wire.parseDate("2026-12-01T09:00:00Z"))
        #expect(times[3] == Wire.parseDate("2026-12-07T09:00:00Z"), "a week on when it's Monday today")
    }

    @Test func aNotificationSaysWhatItsAbout() {
        #expect(NoteItem("d12") == .decision(12))
        #expect(NoteItem("c156")?.route == .card(156))
        #expect(NoteItem("c156")?.key == "c156")
        #expect(NoteItem("t3") == nil)
        #expect(NoteItem("d") == nil)
        #expect(NoteItem(nil) == nil)
    }

    @Test func theLockScreenOffersEachKindItsOwnButtons() {
        let byKind = Dictionary(uniqueKeysWithValues: Notes.categories.map { ($0.identifier, $0.actions.map(\.identifier)) })
        #expect(byKind["decision"] == ["ask", "later-hour", "later-tomorrow"])
        #expect(byKind["card"] == ["done", "tell", "later-hour", "later-tomorrow"])
        // When they ring: I'm on it first.
        #expect(byKind["urgent-decision"] == ["ack", "ask", "later-hour"])
        #expect(byKind["urgent-card"] == ["ack", "done", "tell", "later-hour"])
        // Every button: Face ID first.
        #expect(Notes.categories.flatMap(\.actions).allSatisfy { $0.options.contains(.authenticationRequired) })
    }

    @Test(arguments: [("development", "sandbox"), ("production", "production")])
    func theProfileSaysWhichPushService(aps: String, service: String) {
        let profile = Data("""
            0\u{01}junk<?xml version="1.0" encoding="UTF-8"?>
            <plist version="1.0"><dict><key>Entitlements</key><dict>
            <key>aps-environment</key><string>\(aps)</string></dict></dict></plist>more junk
            """.utf8)
        #expect(Notes.service(inProfile: profile) == service)
        #expect(Notes.service(inProfile: Data("not a profile".utf8)) == "sandbox")
    }

    @Test func markdownComesApartInBlocks() {
        let blocks = MarkdownBlock.parse("# Title\nOne line\nsame paragraph\n\n- a\n2. b\n> q\n```\ncode\n```")
        #expect(blocks.map(\.kind) == [.heading(1), .paragraph, .bullet("•"), .bullet("2."), .quote, .code])
        #expect(blocks[1].text == "One line\nsame paragraph")
        #expect(blocks[5].text == "code")
    }
}

/// JSON as the daemon writes it (serde: snake_case, nulls, RFC 3339 times).
enum Fixtures {
    static let brief = #"""
    {
      "needs_you": [{
        "decision_id": 12, "task_id": 31, "task_title": "Fix the flaky test", "project": "storefront",
        "refs": [{"kind": "pr", "provider": "github", "id": "#518", "repo": "example/storefront", "url": "https://github.com/example/storefront/pull/518"}],
        "kind": {"type": "worker_question"}, "priority": "P1",
        "question": "Retry the flaky test, or skip it?", "context": "It failed 3 of 10 runs.",
        "options": ["Retry", "Skip"],
        "choices": [
          {"option": "Retry", "does": "Run CI again", "pros": ["Keeps coverage"], "cons": [], "one_way": false},
          {"option": "Skip", "does": "Ship without it", "pros": [], "cons": ["Could hide a bug"], "one_way": true}
        ],
        "recommendation": "Retry", "recommendation_reason": "It passed twice since.",
        "asked": [{"question": "Why flaky?", "answer": null, "error": null, "asked_at": "2026-12-04T03:00:00.123456Z", "answered_at": null}],
        "created_at": "2026-12-04T02:59:00.5Z"
      }],
      "cards": [{
        "id": 5, "title": "Reply to Sam", "body": "Sam asked about **Friday**.", "tone": "info", "task_id": null,
        "situation_id": null, "priority": "P2", "links": [], "checks": [{"name": "CI", "status": "pass", "summary": "ok"}],
        "facts": [], "actions": [{"label": "Open a PR", "detail": "Ready to merge"}],
        "visual": {"type": "facts", "facts": [{"label": "CI", "value": "passing", "tone": "ok"}]},
        "signal_id": null, "project": "storefront", "keep": false, "refs": [], "origin": null,
        "reply": {"via": "slack", "to": "Sam", "place": "#releases", "said": "Friday?", "draft": "Yes, Friday works.", "url": null, "channel": "C1", "thread_ts": null, "sent_at": null},
        "artifacts": [{"title": "Write-up", "path": "/tmp/x.md"}],
        "source": {"via": "slack", "url": "https://example.slack.com/archives/C1/p1", "place": "#releases", "from": "Sam"},
        "space": "Example", "merged": [{"id": 4, "title": "Deploy window"}], "by": "lead",
        "created_at": "2026-12-04T02:00:00Z", "updated_at": "2026-12-04T02:30:00Z"
      }],
      "in_progress": [{"task_id": 31, "situation_id": 7, "title": "Fix the flaky test", "status": "awaiting_decision", "summary": "Found it", "repo": "/code/storefront", "last_activity_at": "2026-12-04T03:00:00Z", "signal_id": null, "line": "t31 …", "unverified": false}],
      "done": [], "blocked": [], "pending": [40],
      "usage": [{"agent": "claude", "resets_at": null, "since": "2026-12-04T01:00:00Z", "message": "limit", "queued": [31], "checked_at": null}],
      "later": [{"key": "s3", "title": "Follow up", "at": null, "waiting_for": "a Slack message from Sam"}]
    }
    """#
}
